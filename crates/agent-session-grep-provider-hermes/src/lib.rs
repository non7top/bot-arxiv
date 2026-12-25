//! Hermes agent provider adapter.
//!
//! Two mutually exclusive variants:
//!
//! * `hermes/session-json-v1` (unchanged): Hermes session transcripts from
//!   `~/.hermes/sessions/session_<id>.json` (canonical format: full
//!   transcript + metadata; sibling `<id>.jsonl` files hold only partial
//!   recent state and are ignored). The top level carries `session_id`,
//!   `session_start`, and a `messages` array of `{role, content,
//!   reasoning?, timestamp?, tool_call_id?, tool_calls?}`.
//! * `hermes/sqlite-state-v1` (see [`sqlite_state`]): `~/.hermes/state.db`
//!   and `~/.hermes/profiles/<name>/state.db`, identified by their
//!   `sessions` / `messages` tables and key columns.
//!
//! Variant dispatch is decided by the bytes alone: a SQLite header can never
//! start a JSON object document, so each byte stream is claimed by exactly one
//! variant; a stream that would satisfy both is refused as ambiguous instead of
//! being guessed. Everything the JSON variant accepted before behaves
//! byte-for-byte as before - the SQLite path is additive.
//!
//! Format evidence: hstry (MIT) `adapters/hermes/adapter.ts` @88b78b1 for the
//! session JSON; NousResearch/hermes-agent `hermes_state_common.py` (schema
//! version 30, blob `e35e61a06a3c69ebea6b37accec72d10cead20dc`) for the
//! `state.db` column shape. Field shapes and the per-message extraction are
//! adapted from those sources under their licenses.

use std::io::BufRead;

use agent_session_grep_ports::MetadataResolution;
use agent_session_grep_ports::json_stream::{ArrayValue, JsonHeader, Visit, stream_json_array};
use agent_session_grep_ports::{
    AdapterManifest, CanonicalEventSink, Confidence, JSON_FAMILY_MAX_SOURCE_BYTES, MessageEvent,
    ParseReport, ProbeResult, ProviderAdapter, ProviderError, ReadOnlySource,
    STREAM_RECORD_MAX_BYTES, SliceSource, manifest_for, read_bounded_source,
};

mod sqlite_state;

/// Variant id of the session JSON document variant.
const VARIANT_ID: &str = "hermes/session-json-v1";

/// Fail closed when one byte stream would be claimed by both variants.
///
/// The two variants read disjoint formats (a file cannot both start with
/// `SQLite format 3\0` and be a JSON object document), so this guard is a
/// contract assertion rather than a live branch - but if a future format makes
/// both claims true, refusing beats guessing.
fn exclusive_claim(sqlite: bool, json: bool) -> Result<(), ProviderError> {
    if sqlite && json {
        return Err(ProviderError::AmbiguousVariant(
            "bytes match both `hermes/sqlite-state-v1` and `hermes/session-json-v1`".into(),
        ));
    }
    Ok(())
}

/// Hermes agent adapter: parses `session_<id>.json` transcripts.
pub struct OpenHermesAdapter;

impl OpenHermesAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for OpenHermesAdapter {
    fn default() -> Self {
        Self::new()
    }
}

/// One element of the session's `messages` array; unknown fields are ignored.
#[derive(serde::Deserialize)]
struct HermesMessage {
    #[serde(default)]
    role: String,
    #[serde(default)]
    content: Option<String>,
    #[serde(default)]
    reasoning: Option<String>,
    /// Raw `timestamp`: string (ISO) or number (seconds or milliseconds).
    #[serde(default)]
    timestamp: Option<serde_json::Value>,
}

impl ProviderAdapter for OpenHermesAdapter {
    fn provider_id(&self) -> &str {
        "hermes"
    }

    fn manifest(&self) -> AdapterManifest {
        manifest_for(
            self.provider_id(),
            Some(1),
            &[
                "sibling <id>.jsonl files (partial recent state) are ignored; only session_<id>.json is parsed",
                "no byte spans (whole-file JSON); message timestamps fall back to session_start when absent",
                "the additive `hermes/sqlite-state-v1` variant reads state.db snapshots through a private read-only copy (single pinned read transaction); the capability row above still advertises only the JSON variant",
                "state.db messages report no adopted native id: `messages.id` is a per-database rowid, so canonical message identity stays document-scoped and rowids appear only in diagnostics",
                "state.db tool calls decode both documented shapes but every call/result association is non-authoritative: no call id is synthesized, no parent edge and no tool activity is emitted",
                "state.db rows/cells/tool calls are bounded (4_096 sessions, 250_000 messages, 8 MiB per cell, 64 MiB per database, 32 tool calls per message, 200_000 per database); exceeding a bound fails the source instead of truncating it",
                "session JSON is read one message at a time with no total size cap; a truncated or damaged document indexes its complete leading messages and reports the rest in a diagnostic",
                "the production whole-source ceiling for a state.db stays 32 MiB, so a larger one is rejected by the selection layer before this adapter runs; the adapter's own 1 GiB snapshot cap only applies to direct byte callers",
                "discovery still registers only `~/.hermes/sessions`: state.db sources are ingested by explicit path until a multi-root discovery table exists",
            ],
        )
    }

    fn probe(&self, bytes: &[u8]) -> Result<ProbeResult, ProviderError> {
        self.probe_source(&SliceSource::new(bytes))
    }

    fn probe_source(&self, source: &dyn ReadOnlySource) -> Result<ProbeResult, ProviderError> {
        if starts_with_sqlite_header(source)? {
            exclusive_claim(true, probe_session_json(source).is_ok())?;
            return sqlite_state::probe(&read_state_db(source)?);
        }
        probe_session_json(source)
    }

    fn parse(
        &self,
        bytes: &[u8],
        sink: &mut dyn CanonicalEventSink,
    ) -> Result<ParseReport, ProviderError> {
        self.parse_source(&SliceSource::new(bytes), sink)
    }

    fn parse_source(
        &self,
        source: &dyn ReadOnlySource,
        sink: &mut dyn CanonicalEventSink,
    ) -> Result<ParseReport, ProviderError> {
        if starts_with_sqlite_header(source)? {
            return sqlite_state::parse(&read_state_db(source)?, sink);
        }
        parse_session_json(source, sink)
    }
}

fn starts_with_sqlite_header(source: &dyn ReadOnlySource) -> Result<bool, ProviderError> {
    let mut reader = source
        .open()
        .map_err(|e| ProviderError::Io(e.to_string()))?;
    let head = reader
        .fill_buf()
        .map_err(|e| ProviderError::Io(e.to_string()))?;
    Ok(sqlite_state::has_sqlite_header(head))
}

/// `state.db` is buffered whole; this is the 32 MiB ceiling the variant has always had.
fn read_state_db(source: &dyn ReadOnlySource) -> Result<Vec<u8>, ProviderError> {
    read_bounded_source(source, JSON_FAMILY_MAX_SOURCE_BYTES)
}

/// Messages the probe examines.
const PROBE_SAMPLE_MESSAGES: usize = 64;

/// Probe the `hermes/session-json-v1` document variant.
fn probe_session_json(source: &dyn ReadOnlySource) -> Result<ProbeResult, ProviderError> {
    if source
        .is_blank()
        .map_err(|e| ProviderError::Io(e.to_string()))?
    {
        return Err(ProviderError::AmbiguousVariant(
            "empty input: nothing to probe".into(),
        ));
    }
    let mut sampled = 0usize;
    let mut role_ok = true;
    let end = stream_json_array(
        source,
        Some("messages"),
        &["session_id"],
        STREAM_RECORD_MAX_BYTES,
        &mut |_, _, message| {
            sampled += 1;
            role_ok &= message.get("role").is_some();
            Ok(if sampled < PROBE_SAMPLE_MESSAGES {
                Visit::Continue
            } else if role_ok {
                Visit::Stop
            } else {
                // `session_id` may follow the messages and decides this case.
                Visit::SkipRest
            })
        },
    )?;
    if sampled == 0 {
        // Damage after the sampled messages does not change what the sample shows.
        if let Some(problem) = end.problem {
            return Err(ProviderError::AmbiguousVariant(format!(
                "not a Hermes session JSON object: {problem}"
            )));
        }
        // Empty transcript: reject outright (nothing to parse), even when a
        // `session_id` is present.
        if end.array_value == ArrayValue::Array {
            return Err(ProviderError::AmbiguousVariant(
                "top-level `messages` array is empty".into(),
            ));
        }
    }

    let mut matched = Vec::new();
    let mut unmatched = Vec::new();

    let messages_ok = match end.array_value {
        ArrayValue::Array => {
            matched.push(format!(
                "top-level `messages` array, first {sampled} element(s) sampled"
            ));
            if !role_ok {
                unmatched.push("some message elements lack a `role` field".into());
            }
            role_ok
        }
        ArrayValue::Null | ArrayValue::Other => {
            unmatched.push("top-level `messages` is not an array".into());
            false
        }
        ArrayValue::Absent => false,
    };

    let session_id_ok = end
        .header
        .get("session_id")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|s| !s.trim().is_empty());

    if !messages_ok && !session_id_ok {
        return Err(ProviderError::AmbiguousVariant(
            "no Hermes `messages` array with role-bearing elements, nor a `session_id`".into(),
        ));
    }
    if session_id_ok {
        matched.push("top-level `session_id` present".into());
    }

    Ok(ProbeResult {
        variant_id: VARIANT_ID.to_string(),
        confidence: Confidence::Confirmed,
        matched_evidence: matched,
        unmatched_evidence: unmatched,
    })
}

fn start_of(header: &JsonHeader) -> Option<String> {
    header
        .get("session_start")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
}

/// `session_start` is the timestamp of messages without their own, so it must be
/// known before the first message even when the key follows the `messages` array.
fn session_start_of(source: &dyn ReadOnlySource) -> Result<Option<String>, ProviderError> {
    let mut at_first = None;
    let end = stream_json_array(
        source,
        Some("messages"),
        &["session_start"],
        STREAM_RECORD_MAX_BYTES,
        &mut |header, _, _| {
            at_first = Some(start_of(header));
            Ok(Visit::Stop)
        },
    )?;
    match at_first {
        Some(Some(start)) => Ok(Some(start)),
        None => Ok(start_of(&end.header)),
        Some(None) => {
            let end = stream_json_array(
                source,
                Some("messages"),
                &["session_start"],
                STREAM_RECORD_MAX_BYTES,
                &mut |_, _, _| Ok(Visit::SkipRest),
            )?;
            Ok(start_of(&end.header))
        }
    }
}

/// Parse the `hermes/session-json-v1` document variant.
fn parse_session_json(
    source: &dyn ReadOnlySource,
    sink: &mut dyn CanonicalEventSink,
) -> Result<ParseReport, ProviderError> {
    let session_start = session_start_of(source)?;
    let mut report = ParseReport::default();
    let mut seq: u32 = 0;

    let end = stream_json_array(
        source,
        Some("messages"),
        &["session_id"],
        STREAM_RECORD_MAX_BYTES,
        &mut |_, idx, value| {
            let msg: HermesMessage = match serde_json::from_value(value) {
                Ok(msg) => msg,
                Err(e) => {
                    report.skipped += 1;
                    report
                        .diagnostics
                        .push(format!("message {idx}: invalid shape, skipped ({e})"));
                    return Ok(Visit::Continue);
                }
            };
            let role = msg.role.as_str();
            if !matches!(role, "user" | "assistant") {
                return Ok(Visit::Continue);
            }
            let Some(content) = msg.content.as_deref() else {
                return Ok(Visit::Continue);
            };
            if content.trim().is_empty() {
                return Ok(Visit::Continue);
            }
            let text = match msg.reasoning.as_deref().filter(|r| !r.trim().is_empty()) {
                Some(reasoning) => format!("[thinking]\n{reasoning}\n[/thinking]\n{content}"),
                None => content.to_string(),
            };
            let timestamp = msg
                .timestamp
                .as_ref()
                .and_then(serde_json::Value::as_str)
                .or(session_start.as_deref());
            sink.emit_message(MessageEvent {
                session: None,
                seq,
                native_id: "",
                parent_native_id: None,
                role,
                text: &text,
                timestamp,
                is_sidechain: false,
                span: None,
            })
            .map_err(|e| ProviderError::StructuralFatal(e.to_string()))?;
            seq += 1;
            report.committed += 1;
            Ok(Visit::Continue)
        },
    )?;

    if end.array_value == ArrayValue::Other {
        return Err(ProviderError::StructuralFatal(
            "not a Hermes session JSON: `messages` is not an array".into(),
        ));
    }
    if let Some(problem) = end.problem {
        if end.elements == 0 {
            return Err(ProviderError::StructuralFatal(format!(
                "not a Hermes session JSON: {problem}"
            )));
        }
        report.skipped += 1;
        report.diagnostics.push(format!(
            "{problem}: the {} complete messages before it are indexed, the rest of the document is not",
            end.elements
        ));
    }

    if let Some(id) = end
        .header
        .get("session_id")
        .and_then(serde_json::Value::as_str)
        && !id.trim().is_empty()
    {
        let id = id.trim();
        report.session_native_id = Some(id.to_string());
        report.session_observation.provider_session_id =
            MetadataResolution::Resolved(id.to_string());
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_matches_provider_matrix() {
        let adapter = OpenHermesAdapter::new();
        let manifest = adapter.manifest();
        assert_eq!(manifest.provider_id, adapter.provider_id());
        assert_eq!(manifest.supported_variants, vec![VARIANT_ID.to_string()]);
        assert_eq!(manifest.capabilities.provider_id, adapter.provider_id());
        assert_eq!(manifest.capabilities.variant_id, VARIANT_ID);
        assert!(manifest.last_certified_targets.is_empty());
        assert_eq!(manifest.fixture_revision, Some(1));
    }

    /// One captured emitted event, for assertions.
    #[derive(Debug)]
    struct Captured {
        seq: u32,
        native_id: String,
        role: String,
        text: String,
        timestamp: Option<String>,
    }

    #[derive(Default)]
    struct CapturingSink {
        events: Vec<Captured>,
    }

    impl CanonicalEventSink for CapturingSink {
        fn emit_message(
            &mut self,
            event: MessageEvent<'_>,
        ) -> agent_session_grep_ports::PortResult<()> {
            self.events.push(Captured {
                seq: event.seq,
                native_id: event.native_id.to_string(),
                role: event.role.to_string(),
                text: event.text.to_string(),
                timestamp: event.timestamp.map(str::to_string),
            });
            Ok(())
        }
    }

    /// Synthetic Hermes `session_<id>.json` fixture (no real data).
    fn hermes_fixture() -> &'static str {
        r#"{
          "session_id": "hermes-sess-7f3a",
          "model": "hermes-3",
          "base_url": "http://localhost:11434",
          "session_start": "2026-04-18T04:53:25.274422",
          "last_updated": "2026-04-18T05:12:00",
          "message_count": 6,
          "messages": [
            {"role": "system", "content": "You are a coding agent."},
            {"role": "user", "content": "hello world", "timestamp": "2026-04-18T04:53:26"},
            {"role": "assistant", "content": "", "reasoning": "only thinking"},
            {"role": "assistant", "content": "hi there", "reasoning": "thinking hard"},
            {"role": "tool", "content": "tool output", "tool_call_id": "tc-1", "tool_name": "read_file"},
            {"role": "user", "content": "next question"}
          ]
        }"#
    }

    #[test]
    fn probe_confirms_hermes_session_json() {
        let adapter = OpenHermesAdapter::new();
        let result = adapter.probe(hermes_fixture().as_bytes()).unwrap();
        assert_eq!(result.variant_id, VARIANT_ID);
        assert_eq!(result.confidence, Confidence::Confirmed);
        assert!(!result.matched_evidence.is_empty());
    }

    #[test]
    fn probe_rejects_plain_json() {
        let adapter = OpenHermesAdapter::new();
        let err = adapter.probe(br#"{"foo": 1, "bar": 2}"#).unwrap_err();
        assert!(matches!(err, ProviderError::AmbiguousVariant(_)));
    }

    #[test]
    fn probe_rejects_empty_bytes() {
        let adapter = OpenHermesAdapter::new();
        assert!(adapter.probe(b"").is_err());
    }

    #[test]
    fn probe_rejects_empty_messages_array() {
        let adapter = OpenHermesAdapter::new();
        let fixture = br#"{"session_id": "s1", "messages": []}"#;
        let err = adapter.probe(fixture).unwrap_err();
        assert!(matches!(err, ProviderError::AmbiguousVariant(_)));
    }

    #[test]
    fn probe_rejects_json_without_hermes_markers() {
        let adapter = OpenHermesAdapter::new();
        // A non-string `session_id` is not a Hermes marker.
        let fixture = br#"{"session_id": 42}"#;
        let err = adapter.probe(fixture).unwrap_err();
        assert!(matches!(err, ProviderError::AmbiguousVariant(_)));
    }

    #[test]
    fn parse_extracts_user_assistant_messages() {
        let adapter = OpenHermesAdapter::new();
        let mut sink = CapturingSink::default();
        let report = adapter
            .parse(hermes_fixture().as_bytes(), &mut sink)
            .unwrap();

        assert_eq!(report.committed, 3);
        assert_eq!(
            report.session_native_id.as_deref(),
            Some("hermes-sess-7f3a")
        );
        assert_eq!(
            report.session_observation.provider_session_id,
            MetadataResolution::Resolved("hermes-sess-7f3a".to_string())
        );

        let events = sink.events;
        assert_eq!(events.len(), 3);
        // System/tool/empty-content messages are skipped; no durable per-message
        // id exists, so native_id is empty and the composition root derives a
        // document-scoped id.
        assert_eq!(events[0].seq, 0);
        assert_eq!(events[0].native_id, "");
        assert_eq!(events[0].role, "user");
        assert_eq!(events[0].text, "hello world");
        assert_eq!(events[0].timestamp.as_deref(), Some("2026-04-18T04:53:26"));
        // Reasoning is kept as a [thinking] block; no own timestamp → fallback
        // to session_start.
        assert_eq!(events[1].seq, 1);
        assert_eq!(events[1].native_id, "");
        assert_eq!(events[1].role, "assistant");
        assert_eq!(
            events[1].text,
            "[thinking]\nthinking hard\n[/thinking]\nhi there"
        );
        assert_eq!(
            events[1].timestamp.as_deref(),
            Some("2026-04-18T04:53:25.274422")
        );
        assert_eq!(events[2].seq, 2);
        assert_eq!(events[2].native_id, "");
        assert_eq!(events[2].role, "user");
        assert_eq!(events[2].text, "next question");
        assert_eq!(
            events[2].timestamp.as_deref(),
            Some("2026-04-18T04:53:25.274422")
        );
    }

    #[test]
    fn parse_system_only_transcript_commits_nothing() {
        let adapter = OpenHermesAdapter::new();
        let fixture = r#"{
          "session_id": "hermes-sess-0",
          "messages": [
            {"role": "system", "content": "You are a coding agent."},
            {"role": "tool", "content": "tool output", "tool_call_id": "tc-1"}
          ]
        }"#;
        let mut sink = CapturingSink::default();
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 0);
        assert!(sink.events.is_empty());
    }

    #[test]
    fn parse_without_session_id_leaves_unresolved() {
        let adapter = OpenHermesAdapter::new();
        let fixture = r#"{
          "messages": [
            {"role": "user", "content": "hello"}
          ]
        }"#;
        let mut sink = CapturingSink::default();
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 1);
        assert_eq!(report.session_native_id, None);
        assert_eq!(
            report.session_observation.provider_session_id,
            MetadataResolution::Missing
        );
    }

    #[test]
    fn parse_passes_noise_shaped_user_text_through_verbatim() {
        // 钉住测试：Hermes session JSON 没有 system-reminder / AGENTS.md /
        // 环境上下文等注入概念（系统层走 role:"system"，已被角色门跳过）。
        // 形似噪声的 user 文本必须逐字透传，防止将来把别家格式的过滤规则
        // 盲目搬来造成 silent drift。
        let adapter = OpenHermesAdapter::new();
        let fixture = r##"{
          "session_id": "hermes-sess-noise",
          "messages": [
            {"role": "user", "content": "<system-reminder>reminder text</system-reminder>"},
            {"role": "user", "content": "# AGENTS.md instructions"}
          ]
        }"##;
        let mut sink = CapturingSink::default();
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 2);
        assert_eq!(report.skipped, 0);
        assert_eq!(
            sink.events[0].text,
            "<system-reminder>reminder text</system-reminder>"
        );
        assert_eq!(sink.events[1].text, "# AGENTS.md instructions");
    }

    #[test]
    fn truncated_session_indexes_the_complete_leading_messages() {
        let adapter = OpenHermesAdapter::new();
        let fixture = r#"{"session_id": "s-cut", "session_start": "2026-04-18T04:53:25",
          "messages": [
            {"role": "user", "content": "first"},
            {"role": "assistant", "content": "second"},
            {"role": "user", "content": "thi"#;
        let source = SliceSource::new(fixture.as_bytes());
        assert_eq!(
            adapter.probe_source(&source).unwrap().confidence,
            Confidence::Confirmed
        );
        let mut sink = CapturingSink::default();
        let report = adapter.parse_source(&source, &mut sink).unwrap();
        assert_eq!(report.committed, 2);
        assert_eq!(report.skipped, 1);
        assert_eq!(report.session_native_id.as_deref(), Some("s-cut"));
        assert_eq!(sink.events[1].text, "second");
        assert_eq!(
            sink.events[1].timestamp.as_deref(),
            Some("2026-04-18T04:53:25")
        );
        assert!(
            report.diagnostics.iter().any(|d| d.contains("ends early")),
            "{:?}",
            report.diagnostics
        );
    }

    #[test]
    fn session_without_a_complete_message_is_still_refused() {
        let adapter = OpenHermesAdapter::new();
        let source = SliceSource::new(br#"{"session_id": "s", "messages": [{"role": "us"#);
        let mut sink = CapturingSink::default();
        assert!(matches!(
            adapter.parse_source(&source, &mut sink),
            Err(ProviderError::StructuralFatal(_))
        ));
    }

    #[test]
    fn session_above_the_old_source_cap_is_streamed() {
        let adapter = OpenHermesAdapter::new();
        let filler = "x".repeat(1024 * 1024);
        let count = 34;
        let messages: Vec<String> = (0..count)
            .map(|i| format!(r#"{{"role":"user","content":"{i} {filler}"}}"#))
            .collect();
        let document = format!(
            r#"{{"session_id":"s-big","messages":[{}]}}"#,
            messages.join(",")
        );
        assert!(
            document.len() as u64 > agent_session_grep_ports::JSON_FAMILY_MAX_SOURCE_BYTES,
            "fixture must exceed the old cap"
        );
        let source = SliceSource::new(document.as_bytes());
        assert_eq!(
            adapter.probe_source(&source).unwrap().confidence,
            Confidence::Confirmed
        );
        let mut sink = CapturingSink::default();
        let report = adapter.parse_source(&source, &mut sink).unwrap();
        assert_eq!(report.committed, count);
        assert_eq!(report.skipped, 0);
        assert_eq!(report.session_native_id.as_deref(), Some("s-big"));
    }

    #[test]
    fn session_start_after_the_messages_still_dates_them() {
        let adapter = OpenHermesAdapter::new();
        let fixture = r#"{"messages": [{"role": "user", "content": "late header"}],
          "session_start": "2026-04-18T04:53:25"}"#;
        let mut sink = CapturingSink::default();
        adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(
            sink.events[0].timestamp.as_deref(),
            Some("2026-04-18T04:53:25")
        );
    }

    #[test]
    fn message_of_an_unexpected_shape_is_skipped_not_fatal() {
        let adapter = OpenHermesAdapter::new();
        let fixture = r#"{"session_id": "s", "messages": [
            {"role": "user", "content": ["not", "text"]},
            {"role": "user", "content": "kept"}]}"#;
        let mut sink = CapturingSink::default();
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 1);
        assert_eq!(report.skipped, 1);
        assert_eq!(sink.events[0].text, "kept");
    }

    #[test]
    fn non_array_messages_is_refused() {
        let adapter = OpenHermesAdapter::new();
        let mut sink = CapturingSink::default();
        assert!(matches!(
            adapter.parse(br#"{"session_id": "s", "messages": 7}"#, &mut sink),
            Err(ProviderError::StructuralFatal(_))
        ));
    }

    #[test]
    fn state_db_above_the_ceiling_is_refused_with_a_size_error() {
        let adapter = OpenHermesAdapter::new();
        let mut big = b"SQLite format 3\0".to_vec();
        big.resize(JSON_FAMILY_MAX_SOURCE_BYTES as usize + 1, 0);
        let source = SliceSource::new(&big);
        assert!(matches!(
            adapter.probe_source(&source),
            Err(ProviderError::SourceTooLarge { .. })
        ));
    }
}
