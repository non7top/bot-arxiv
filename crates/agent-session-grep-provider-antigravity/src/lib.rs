//! Antigravity CLI provider adapter.
//!
//! Parses Antigravity's transcript JSONL: per session, the CLI writes
//! `~/.gemini/antigravity-cli/brain/<session-uuid>/.system_generated/logs/
//! transcript.jsonl`. Each line is a step record carrying `step_index`
//! (monotonic sequence), `source` (USER_EXPLICIT / SYSTEM / MODEL / ...),
//! `type` (USER_INPUT / CONVERSATION_HISTORY / PLANNER_RESPONSE / ...),
//! `status`, `created_at` (ISO-8601), plus optional `content`, `thinking`,
//! and `tool_calls`.
//!
//! `USER_EXPLICIT` maps to `user` and `MODEL` to `assistant`. The text of a step is its
//! `content`, then `thinking`, then each entry of `tool_calls` (tool name and every string
//! argument), then `error`. `SYSTEM_MESSAGE` and `ERROR_MESSAGE` steps (source `SYSTEM` or
//! `SYSTEM_SDK`) become `system` messages. Other system steps (checkpoints, history dumps,
//! rules, ephemeral messages) are not indexed; a diagnostic counts them by type.
//!
//! `transcript_full.jsonl` holds the same steps with long fields in full;
//! `transcript.jsonl` keeps the first and last 2048 characters of such a field
//! around a marker. Each message carries a step-local id (`step<N>-<hash>`) that
//! is equal for both forms of a step, so the store merges them into one message
//! and keeps the longer text.
//!
//! Format evidence: 2026-08-15 provider-evidence-wave research, Antigravity
//! local sample `~/.gemini/antigravity-cli/brain/` (structural shapes only).

use agent_session_grep_ports::{
    AdapterManifest, CanonicalEventSink, Confidence, MessageEvent, ParseReport, ProbeResult,
    ProviderAdapter, ProviderError, manifest_for,
};

/// Variant id surfaced in probe results.
const VARIANT_ID: &str = "antigravity/transcript-jsonl-v1";

/// Additive variant for `history.jsonl`, the prompt history next to `brain/`.
///
/// Each line is a prompt the user typed: `display` (text), `timestamp` (Unix milliseconds),
/// `workspace`, and `conversationId` plus an optional `type` (`slash_command`, `shell`).
/// Prompts that start a conversation are also steps of its transcript, so only the records a
/// transcript cannot hold are indexed: slash commands, shell commands and prompts without a
/// conversation.
pub const HISTORY_VARIANT_ID: &str = "antigravity/history-jsonl-v1";

/// Number of non-blank lines to sample during probe (bounded, RFC-0002 §7).
const SAMPLE_LINE_LIMIT: usize = 50;

/// Antigravity CLI adapter: parses `transcript.jsonl` step records.
///
/// The transcript itself carries no session id — identity lives in the
/// `brain/<uuid>` directory name, which the byte-stream contract cannot see.
/// The report therefore leaves identity unset and records the limitation in
/// diagnostics instead of fabricating an id.
pub struct AntigravityAdapter;

impl AntigravityAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for AntigravityAdapter {
    fn default() -> Self {
        Self::new()
    }
}

/// Minimal deserialization target for one Antigravity step record.
///
/// Only fields needed for probe/parse are modeled; unknown fields (status,
/// tool_calls, ...) are silently ignored (forward-compatible).
#[derive(serde::Deserialize)]
struct StepRecord {
    #[serde(default)]
    step_index: Option<u64>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    r#type: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    content: Option<serde_json::Value>,
    #[serde(default)]
    thinking: Option<String>,
    /// Only an array of `{name, args}` objects is read; any other shape adds no text.
    #[serde(default)]
    tool_calls: Option<serde_json::Value>,
    /// Only a string is read (error steps also carry other shapes).
    #[serde(default)]
    error: Option<serde_json::Value>,
    /// Names of the fields the export cut short; only whether any is listed is used.
    #[serde(default)]
    truncated_fields: Option<serde_json::Value>,
}

/// One line of `history.jsonl`.
#[derive(serde::Deserialize)]
struct HistoryRecord {
    #[serde(default)]
    display: Option<String>,
    /// Unix milliseconds.
    #[serde(default)]
    timestamp: Option<i64>,
    #[serde(default)]
    workspace: Option<String>,
    #[serde(default, rename = "conversationId")]
    conversation_id: Option<String>,
    #[serde(default)]
    r#type: Option<String>,
}

impl HistoryRecord {
    /// The conversation the prompt belongs to; blank counts as none.
    fn conversation(&self) -> Option<&str> {
        self.conversation_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
    }

    /// True for a record the transcripts cannot contain (see [`HISTORY_VARIANT_ID`]).
    fn is_supplementary(&self) -> bool {
        matches!(self.r#type.as_deref(), Some("slash_command" | "shell"))
            || self.conversation().is_none()
    }
}

/// True when a JSON value has the shape of a `history.jsonl` line: text and a numeric time,
/// and none of the step fields.
fn looks_like_history_record(value: &serde_json::Value) -> bool {
    value.get("step_index").is_none()
        && value
            .get("display")
            .is_some_and(serde_json::Value::is_string)
        && value
            .get("timestamp")
            .is_some_and(serde_json::Value::is_number)
}

impl StepRecord {
    /// True when the export lists at least one field it cut short.
    fn has_cut_fields(&self) -> bool {
        self.truncated_fields
            .as_ref()
            .and_then(serde_json::Value::as_array)
            .is_some_and(|fields| !fields.is_empty())
    }

    /// The text that identifies a step across its truncated and full forms: the first of
    /// content, thinking and error that is not blank.
    fn primary_text(&self) -> &str {
        let content = self.content.as_ref().and_then(serde_json::Value::as_str);
        let error = self.error.as_ref().and_then(serde_json::Value::as_str);
        [content, self.thinking.as_deref(), error]
            .into_iter()
            .flatten()
            .find(|text| !text.trim().is_empty())
            .unwrap_or("")
    }

    /// Searchable text of the step: content, thinking, each tool call (its name, then every
    /// string argument) and the error, separated by blank lines. Empty when the step has none.
    fn full_text(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        let content = self.content.as_ref().and_then(serde_json::Value::as_str);
        let error = self.error.as_ref().and_then(serde_json::Value::as_str);
        for text in [content, self.thinking.as_deref()].into_iter().flatten() {
            if !text.trim().is_empty() {
                parts.push(text.to_string());
            }
        }
        if let Some(calls) = self
            .tool_calls
            .as_ref()
            .and_then(serde_json::Value::as_array)
        {
            for call in calls {
                let mut lines: Vec<&str> = Vec::new();
                if let Some(name) = call.get("name").and_then(serde_json::Value::as_str)
                    && !name.trim().is_empty()
                {
                    lines.push(name);
                }
                if let Some(args) = call.get("args") {
                    agent_session_grep_ports::collect_json_strings(args, &mut lines);
                }
                if !lines.is_empty() {
                    parts.push(lines.join("\n"));
                }
            }
        }
        if let Some(error) = error
            && !error.trim().is_empty()
            && content != Some(error)
        {
            parts.push(error.to_string());
        }
        parts.join("\n\n")
    }
}

impl ProviderAdapter for AntigravityAdapter {
    fn provider_id(&self) -> &str {
        "antigravity"
    }

    fn manifest(&self) -> AdapterManifest {
        manifest_for(
            self.provider_id(),
            Some(1),
            &[
                "session identity lives in the brain/<uuid> directory name, not in the transcript file; session_native_id is left unset",
                "tool activity is not emitted as activities (they cannot anchor to a message); tool calls are part of the message text",
                "system steps other than SYSTEM_MESSAGE and ERROR_MESSAGE (checkpoints, history dumps, rules, ephemeral messages) are not indexed",
                "the additive `antigravity/history-jsonl-v1` variant reads `history.jsonl` and indexes only prompts a transcript cannot hold (slash commands, shell commands, prompts without a conversation); the capability row above still advertises only the transcript variant",
            ],
        )
    }

    fn probe(&self, bytes: &[u8]) -> Result<ProbeResult, ProviderError> {
        let (decoded, _) = agent_session_grep_ports::decode_lossy(bytes);
        let text: &str = &decoded;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);

        let mut matched = Vec::new();
        let mut unmatched = Vec::new();

        let mut sample: Vec<(usize, &str)> = Vec::new();
        for (idx, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            if sample.len() == SAMPLE_LINE_LIMIT {
                break;
            }
            sample.push((idx + 1, line));
        }

        if sample.is_empty() {
            return Err(ProviderError::AmbiguousVariant(
                "empty input: no non-blank lines to probe".into(),
            ));
        }

        let mut json_lines = 0usize;
        let mut step_records = 0usize;
        let mut source_records = 0usize;
        let mut history_records = 0usize;

        for &(line_no, line) in &sample {
            match serde_json::from_str::<serde_json::Value>(line) {
                Ok(v) => {
                    json_lines += 1;
                    if looks_like_history_record(&v) {
                        history_records += 1;
                    }
                    if v.get("step_index").is_some() {
                        step_records += 1;
                        if v.get("source").is_some() {
                            source_records += 1;
                        }
                    }
                }
                Err(_) => {
                    unmatched.push(format!("line {line_no}: not valid JSON"));
                }
            }
        }

        if json_lines == 0 {
            return Err(ProviderError::AmbiguousVariant(format!(
                "no JSON lines parsed in {0} sampled lines",
                sample.len()
            )));
        }

        matched.push(format!("{json_lines} sampled lines are valid JSON"));

        // `step_index` is the Antigravity discriminator: refuse without it so
        // plain JSONL never competes with other adapters (RFC-0002 §3).
        if step_records == 0 {
            if history_records > 0 {
                matched.push(format!(
                    "{history_records} records carry display + timestamp (prompt history)"
                ));
                // A bare {display, timestamp} shape is not unique to Antigravity: it is
                // confirmed only together with the conversation and workspace keys.
                let confidence = if history_records == json_lines
                    && sample.iter().any(|(_, line)| {
                        line.contains("\"conversationId\"") || line.contains("\"workspace\"")
                    }) {
                    Confidence::Confirmed
                } else {
                    Confidence::Low
                };
                return Ok(ProbeResult {
                    variant_id: HISTORY_VARIANT_ID.to_string(),
                    confidence,
                    matched_evidence: matched,
                    unmatched_evidence: unmatched,
                });
            }
            return Err(ProviderError::AmbiguousVariant(
                "no antigravity step_index records found in sampled lines".into(),
            ));
        }

        let confidence = if source_records > 0 {
            matched.push(format!(
                "{source_records} step records carry step_index + source"
            ));
            Confidence::Confirmed
        } else {
            matched.push(format!("{step_records} step records carry step_index"));
            Confidence::High
        };

        Ok(ProbeResult {
            variant_id: VARIANT_ID.to_string(),
            confidence,
            matched_evidence: matched,
            unmatched_evidence: unmatched,
        })
    }

    fn parse(
        &self,
        bytes: &[u8],
        sink: &mut dyn CanonicalEventSink,
    ) -> Result<ParseReport, ProviderError> {
        // 字节兼容路径：把整段字节包成只读切片源，与生产流式路径共用同一实现。
        let source = agent_session_grep_ports::SliceSource::new(bytes);
        self.parse_source(&source, sink)
    }

    fn parse_source(
        &self,
        source: &dyn agent_session_grep_ports::ReadOnlySource,
        sink: &mut dyn CanonicalEventSink,
    ) -> Result<ParseReport, ProviderError> {
        // 流式逐行读取：内存上界是单条记录（manifest max_record_size），
        // 不是文件大小（RFC-0002 §7）。
        let mut lines = agent_session_grep_ports::BoundedLineReader::new(
            source,
            agent_session_grep_ports::STREAM_RECORD_MAX_BYTES,
        )
        .map_err(|e| ProviderError::Io(e.to_string()))?;

        let mut report = ParseReport::default();
        let mut seq: u32 = 0;
        // Steps that are not indexed, by `source/type`.
        let mut left_out: std::collections::BTreeMap<String, u64> = Default::default();
        // Decided by the first line that parses as JSON: a prompt-history file or a transcript.
        let mut history_mode: Option<bool> = None;
        let mut history_in_transcripts = 0u64;

        while let Some(line) = lines.next_record()? {
            // BoundedLineReader already stripped \n/\r and the first-line BOM; spans
            // keep snapshot byte coordinates (start/end match a whole-slice parse).
            let (decoded, lossy) = agent_session_grep_ports::decode_lossy(line.bytes);
            let parse_line: &str = &decoded;
            let line_no = line.number - 1;
            let start = line.start;
            let end = line.end;
            if parse_line.trim().is_empty() {
                continue;
            }
            if lossy {
                report.diagnostics.push(format!(
                    "line {}: invalid UTF-8 replaced with U+FFFD",
                    line_no + 1
                ));
            }

            if history_mode.is_none()
                && let Ok(value) = serde_json::from_str::<serde_json::Value>(parse_line)
            {
                history_mode = Some(looks_like_history_record(&value));
            }
            if history_mode == Some(true) {
                let rec: HistoryRecord = match serde_json::from_str(parse_line) {
                    Ok(rec) => rec,
                    Err(e) => {
                        report.skipped += 1;
                        report
                            .diagnostics
                            .push(format!("line {}: invalid JSON, skipped ({e})", line_no + 1));
                        continue;
                    }
                };
                let text = rec.display.as_deref().unwrap_or("");
                let Some(timestamp_ms) = rec.timestamp else {
                    report.skipped += 1;
                    report.diagnostics.push(format!(
                        "line {}: history record without a timestamp, skipped",
                        line_no + 1
                    ));
                    continue;
                };
                if text.trim().is_empty() {
                    continue;
                }
                if !rec.is_supplementary() {
                    history_in_transcripts += 1;
                    continue;
                }
                let conversation = rec.conversation();
                let workspace = rec.workspace.as_deref().unwrap_or("");
                // One session per workspace, never a conversation's own session: a
                // conversation's session id is scoped by its transcript's directory, which
                // this file does not know. The caller adds no resume claim for this variant.
                let session_native = format!("prompt-history:{workspace}");
                let identity = agent_session_grep_ports::ProviderSessionIdentity {
                    source_key: session_native.clone(),
                    observation: agent_session_grep_ports::ProviderSessionObservation {
                        provider_session_id: agent_session_grep_ports::MetadataResolution::Resolved(
                            session_native,
                        ),
                        ..Default::default()
                    },
                };
                let native_id = prompt_local_id(conversation, timestamp_ms, text);
                let stamp = rfc3339_from_millis(timestamp_ms);
                sink.emit_message(MessageEvent {
                    session: Some(&identity),
                    seq,
                    native_id: &native_id,
                    parent_native_id: None,
                    role: "user",
                    text,
                    timestamp: stamp.as_deref(),
                    is_sidechain: false,
                    span: Some((start, end)),
                })
                .map_err(|e| ProviderError::StructuralFatal(e.to_string()))?;
                seq += 1;
                report.committed += 1;
                continue;
            }

            let rec: StepRecord = match serde_json::from_str(parse_line) {
                Ok(r) => r,
                Err(e) => {
                    report.skipped += 1;
                    report
                        .diagnostics
                        .push(format!("line {}: invalid JSON, skipped ({e})", line_no + 1));
                    continue;
                }
            };

            // User and model steps are conversation. Of the system steps only system and
            // error messages are indexed, as `system` messages that search hides unless asked.
            let source = rec.source.as_deref().unwrap_or("");
            let kind = rec.r#type.as_deref().unwrap_or("");
            let role = match (source, kind) {
                // Conversation-history steps are context dumps, not messages.
                (_, "CONVERSATION_HISTORY") => {
                    *left_out.entry(format!("{source}/{kind}")).or_default() += 1;
                    continue;
                }
                ("USER_EXPLICIT", _) => "user",
                ("MODEL", _) => "assistant",
                ("SYSTEM" | "SYSTEM_SDK", "SYSTEM_MESSAGE" | "ERROR_MESSAGE") => "system",
                _ => {
                    *left_out.entry(format!("{source}/{kind}")).or_default() += 1;
                    continue;
                }
            };

            let text = rec.full_text();
            if text.is_empty() {
                continue;
            }
            let text = text.as_str();
            if rec.has_cut_fields() {
                report.truncated_fields += 1;
            }

            let timestamp = rec.created_at.as_deref().filter(|t| is_rfc3339(t));
            // The id is only unique within one conversation: the composition root adds the
            // conversation id, or drops it when there is none, which gives a document-scoped id.
            // It hashes the primary field only: the other fields are cut too in the short form.
            let native_id = rec
                .step_index
                .map(|step| {
                    step_local_id(step, role, rec.created_at.as_deref(), rec.primary_text())
                })
                .unwrap_or_default();

            sink.emit_message(MessageEvent {
                session: None,
                seq,
                native_id: &native_id,
                parent_native_id: None,
                role,
                text,
                timestamp,
                is_sidechain: false,
                span: Some((start, end)),
            })
            .map_err(|e| ProviderError::StructuralFatal(e.to_string()))?;
            seq += 1;
            report.committed += 1;
        }

        if !left_out.is_empty() {
            let counts: Vec<String> = left_out
                .iter()
                .map(|(kind, count)| format!("{kind} x{count}"))
                .collect();
            report
                .diagnostics
                .push(format!("steps not indexed: {}", counts.join(", ")));
        }

        if history_mode == Some(true) {
            if history_in_transcripts > 0 {
                report.diagnostics.push(format!(
                    "{history_in_transcripts} prompts of conversations are not indexed here: their transcripts hold them"
                ));
            }
            lines.report_oversized(&mut report);
            return Ok(report);
        }

        // The transcript has no session id field; identity lives in the
        // `brain/<uuid>` directory name, invisible to the byte-stream
        // contract. Left unset rather than fabricated.
        report
            .diagnostics
            .push("antigravity session identity lives in the brain/<uuid> directory name, not in the transcript file".into());

        lines.report_oversized(&mut report);
        Ok(report)
    }
}

/// Characters of a message compared at each end to tell two forms of one step apart.
const KEY_EDGE_CHARS: usize = 256;

/// Conversation-local id of a step, equal for its truncated and its full form.
///
/// `transcript.jsonl` keeps the first and last 2048 characters of a long field around a marker,
/// so only the edges of the text, the step index, the role and the timestamp are hashed. A step
/// that differs in any of them gets another id and is kept as its own message.
fn step_local_id(step_index: u64, role: &str, created_at: Option<&str>, text: &str) -> String {
    let head_end = text
        .char_indices()
        .nth(KEY_EDGE_CHARS)
        .map_or(text.len(), |(index, _)| index);
    let tail_start = text
        .char_indices()
        .rev()
        .nth(KEY_EDGE_CHARS - 1)
        .map_or(0, |(index, _)| index);
    let mut hasher = blake3::Hasher::new();
    for part in [
        role.as_bytes(),
        created_at.unwrap_or("").as_bytes(),
        &text.as_bytes()[..head_end],
        &text.as_bytes()[tail_start..],
    ] {
        hasher.update(&(part.len() as u64).to_le_bytes());
        hasher.update(part);
    }
    let digest = hasher.finalize().to_hex();
    format!("step{step_index}-{}", &digest.as_str()[..16])
}

/// Conversation-scoped id of a history prompt: equal for the same (conversation, time, text), so
/// a prompt listed twice, or again after the file grows, is one message.
fn prompt_local_id(conversation: Option<&str>, timestamp_ms: i64, text: &str) -> String {
    let digest = blake3::hash(text.as_bytes()).to_hex();
    format!(
        "antigravity:{}:prompt-{timestamp_ms}-{}",
        conversation.unwrap_or("-"),
        &digest.as_str()[..16]
    )
}

/// `YYYY-MM-DDTHH:MM:SS.mmmZ` for Unix milliseconds; `None` outside years 0000-9999.
fn rfc3339_from_millis(millis: i64) -> Option<String> {
    let seconds = millis.div_euclid(1000);
    let milli = millis.rem_euclid(1000);
    let days = seconds.div_euclid(86_400);
    let second_of_day = seconds.rem_euclid(86_400);
    // Civil date from days since 1970-01-01 (proleptic Gregorian).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    if !(0..=9999).contains(&year) {
        return None;
    }
    Some(format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{milli:03}Z",
        second_of_day / 3600,
        second_of_day % 3600 / 60,
        second_of_day % 60
    ))
}

/// Minimal RFC-3339 shape check for `created_at`:
/// `YYYY-MM-DDTHH:MM:SS` plus `Z`/`z`, an optional fractional part, or a
/// numeric `±HH:MM` offset. The provider's original string is passed through
/// unchanged; only clearly non-timestamp values yield `None`.
fn is_rfc3339(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() < 20
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
    {
        return false;
    }
    const DIGIT_POS: [usize; 14] = [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18];
    if !DIGIT_POS.iter().all(|&i| b[i].is_ascii_digit()) {
        return false;
    }

    let suffix = &s[19..];
    // Optional fractional seconds: `.digits` (followed by the zone).
    let suffix = match suffix.strip_prefix('.') {
        Some(fraction) => {
            let digits_end = fraction
                .as_bytes()
                .iter()
                .position(|c| !c.is_ascii_digit())
                .unwrap_or(fraction.len());
            if digits_end == 0 {
                return false;
            }
            &fraction[digits_end..]
        }
        None => suffix,
    };
    match suffix {
        "Z" | "z" => true,
        _ => {
            let ob = suffix.as_bytes();
            ob.len() == 6
                && (ob[0] == b'+' || ob[0] == b'-')
                && ob[1..3].iter().all(u8::is_ascii_digit)
                && ob[3] == b':'
                && ob[4..].iter().all(u8::is_ascii_digit)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_matches_provider_matrix() {
        let adapter = AntigravityAdapter::new();
        let manifest = adapter.manifest();
        assert_eq!(manifest.provider_id, adapter.provider_id());
        assert_eq!(manifest.supported_variants, vec![VARIANT_ID.to_string()]);
        assert_eq!(manifest.capabilities.provider_id, adapter.provider_id());
        assert_eq!(manifest.capabilities.variant_id, VARIANT_ID);
        assert!(manifest.last_certified_targets.is_empty());
        assert_eq!(manifest.fixture_revision, Some(1));
    }

    /// Synthetic Antigravity transcript (never real user data).
    fn transcript_fixture() -> String {
        r#"{"step_index":0,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","created_at":"2026-07-03T13:22:14Z","content":"build the project"}
{"step_index":1,"source":"SYSTEM","type":"CONVERSATION_HISTORY","status":"DONE","created_at":"2026-07-03T13:22:15Z","content":"context dump"}
{"step_index":2,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-07-03T13:22:16Z","content":"plan accepted","thinking":"draft plan","tool_calls":[{"name":"view_file","args":{}}]}
"#
        .to_string()
    }

    /// (seq, native id, role, text, timestamp)
    type RecordedEvent = (u32, String, String, String, Option<String>);

    struct RecordingSink {
        events: Vec<RecordedEvent>,
    }
    impl CanonicalEventSink for RecordingSink {
        fn emit_message(
            &mut self,
            e: MessageEvent<'_>,
        ) -> agent_session_grep_ports::PortResult<()> {
            self.events.push((
                e.seq,
                e.native_id.to_string(),
                e.role.to_string(),
                e.text.to_string(),
                e.timestamp.map(str::to_string),
            ));
            Ok(())
        }
    }

    /// Synthetic `history.jsonl` (never real user data): a prompt that is also a transcript step,
    /// a slash command, a shell command (twice), a prompt without a conversation, a blank one.
    fn history_fixture() -> String {
        let conversation = "11111111-2222-4333-8444-555555555555";
        [
            format!(
                r#"{{"display":"plain prompt","timestamp":1786492800000,"workspace":"/work/demo","conversationId":"{conversation}"}}"#
            ),
            format!(
                r#"{{"display":"/resume","timestamp":1786492801000,"workspace":"/work/demo","conversationId":"{conversation}","type":"slash_command"}}"#
            ),
            format!(
                r#"{{"display":"ls -la","timestamp":1786492802123,"workspace":"/work/demo","conversationId":"{conversation}","type":"shell"}}"#
            ),
            format!(
                r#"{{"display":"ls -la","timestamp":1786492802123,"workspace":"/work/demo","conversationId":"{conversation}","type":"shell"}}"#
            ),
            r#"{"display":"typed before a conversation","timestamp":1786492803000,"workspace":"/work/other"}"#.to_string(),
            format!(
                r#"{{"display":"  ","timestamp":1786492804000,"workspace":"/work/demo","conversationId":"{conversation}","type":"slash_command"}}"#
            ),
        ]
        .join("\n")
            + "\n"
    }

    /// (native id, session key, session native id, text, timestamp)
    type HistoryEvent = (String, String, Option<String>, String, Option<String>);

    struct HistorySink {
        events: Vec<HistoryEvent>,
    }
    impl CanonicalEventSink for HistorySink {
        fn emit_message(
            &mut self,
            e: MessageEvent<'_>,
        ) -> agent_session_grep_ports::PortResult<()> {
            let session = e.session.expect("history prompts carry a session");
            let native = match &session.observation.provider_session_id {
                agent_session_grep_ports::MetadataResolution::Resolved(id) => Some(id.clone()),
                _ => None,
            };
            self.events.push((
                e.native_id.to_string(),
                session.source_key.clone(),
                native,
                e.text.to_string(),
                e.timestamp.map(str::to_string),
            ));
            Ok(())
        }
    }

    #[test]
    fn probe_recognises_prompt_history_as_its_own_variant() {
        let adapter = AntigravityAdapter::new();
        let result = adapter.probe(history_fixture().as_bytes()).unwrap();
        assert_eq!(result.variant_id, HISTORY_VARIANT_ID);
        assert_eq!(result.confidence, Confidence::Confirmed);
    }

    #[test]
    fn probe_does_not_confirm_a_bare_display_and_timestamp_shape() {
        let adapter = AntigravityAdapter::new();
        let result = adapter
            .probe(b"{\"display\":\"x\",\"timestamp\":1}\n")
            .unwrap();
        assert_eq!(result.confidence, Confidence::Low);
    }

    #[test]
    fn history_indexes_only_what_a_transcript_cannot_hold() {
        let adapter = AntigravityAdapter::new();
        let mut sink = HistorySink { events: Vec::new() };
        let report = adapter
            .parse(history_fixture().as_bytes(), &mut sink)
            .unwrap();
        let texts: Vec<&str> = sink.events.iter().map(|e| e.3.as_str()).collect();
        // The plain prompt of a conversation is a transcript step; the blank one has no text.
        assert_eq!(
            texts,
            vec!["/resume", "ls -la", "ls -la", "typed before a conversation"]
        );
        assert_eq!(report.committed, 4);
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.starts_with("1 prompts of conversations are not indexed here")),
            "{:?}",
            report.diagnostics
        );
        // The same (conversation, time, text) is the same message.
        assert_eq!(sink.events[1].0, sink.events[2].0);
        assert_ne!(sink.events[0].0, sink.events[1].0);
        assert!(
            sink.events[0].0.starts_with(
                "antigravity:11111111-2222-4333-8444-555555555555:prompt-1786492801000-"
            )
        );
        // Prompts join the history session of their workspace, whatever their conversation.
        assert_eq!(
            sink.events[0].2.as_deref(),
            Some("prompt-history:/work/demo")
        );
        // Same for a prompt without a conversation.
        assert_eq!(
            sink.events[3].2.as_deref(),
            Some("prompt-history:/work/other")
        );
        assert!(sink.events[3].0.starts_with("antigravity:-:prompt-"));
        assert_eq!(
            sink.events[0].4.as_deref(),
            Some("2026-08-12T00:00:01.000Z")
        );
        assert_eq!(
            sink.events[1].4.as_deref(),
            Some("2026-08-12T00:00:02.123Z")
        );
    }

    #[test]
    fn history_line_without_a_timestamp_is_skipped_and_counted() {
        let adapter = AntigravityAdapter::new();
        let mut sink = HistorySink { events: Vec::new() };
        let fixture = "{\"display\":\"a\",\"timestamp\":1,\"workspace\":\"w\"}\n\
                       {\"display\":\"b\",\"workspace\":\"w\"}\n";
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 1);
        assert_eq!(report.skipped, 1);
    }

    #[test]
    fn unix_milliseconds_convert_to_utc_timestamps() {
        assert_eq!(
            rfc3339_from_millis(0).as_deref(),
            Some("1970-01-01T00:00:00.000Z")
        );
        assert_eq!(
            rfc3339_from_millis(-1).as_deref(),
            Some("1969-12-31T23:59:59.999Z")
        );
        assert_eq!(
            rfc3339_from_millis(951_782_400_000).as_deref(),
            Some("2000-02-29T00:00:00.000Z")
        );
        assert_eq!(
            rfc3339_from_millis(1_786_492_800_123).as_deref(),
            Some("2026-08-12T00:00:00.123Z")
        );
        assert_eq!(rfc3339_from_millis(i64::MAX), None);
    }

    #[test]
    fn probe_rejects_empty_input() {
        let adapter = AntigravityAdapter::new();
        assert!(adapter.probe(b"").is_err());
    }

    #[test]
    fn probe_rejects_non_json_text() {
        let adapter = AntigravityAdapter::new();
        assert!(
            adapter
                .probe(b"this is not json\nneither is this\n")
                .is_err()
        );
    }

    #[test]
    fn probe_rejects_plain_jsonl() {
        let adapter = AntigravityAdapter::new();
        let fixture = "{\"foo\":1}\n{\"bar\":2}\n";
        assert!(adapter.probe(fixture.as_bytes()).is_err());
    }

    #[test]
    fn probe_confirms_antigravity_transcript() {
        let adapter = AntigravityAdapter::new();
        let result = adapter.probe(transcript_fixture().as_bytes()).unwrap();
        assert_eq!(result.variant_id, VARIANT_ID);
        assert_eq!(result.confidence, Confidence::Confirmed);
        assert!(!result.matched_evidence.is_empty());
    }

    #[test]
    fn probe_tolerates_non_json_lines_among_step_records() {
        let adapter = AntigravityAdapter::new();
        let fixture = format!(
            "garbage line\n{}",
            r#"{"step_index":0,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","content":"hi"}"#
        );
        let result = adapter.probe(fixture.as_bytes()).unwrap();
        assert_eq!(result.confidence, Confidence::Confirmed);
        assert!(!result.unmatched_evidence.is_empty());
    }

    #[test]
    fn probe_accepts_a_slice_cut_through_a_multibyte_character() {
        let adapter = AntigravityAdapter::new();
        let mut bytes = transcript_fixture().into_bytes();
        // First byte of a three-byte character, cut off at the end of the slice.
        bytes.extend_from_slice(b"{\"step_index\":3,\"content\":\"cut \xe2");
        let result = adapter.probe(&bytes).unwrap();
        assert_eq!(result.variant_id, VARIANT_ID);
    }

    #[test]
    fn parse_keeps_text_around_invalid_utf8() {
        let adapter = AntigravityAdapter::new();
        let mut fixture = Vec::new();
        fixture.extend_from_slice(
            br#"{"step_index":0,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","content":"before "#,
        );
        fixture.push(0xFF);
        fixture.extend_from_slice(b" after\"}\n");
        fixture.extend_from_slice(
            br#"{"step_index":1,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","content":"next"}"#,
        );
        let mut sink = RecordingSink { events: Vec::new() };
        let report = adapter.parse(&fixture, &mut sink).unwrap();
        assert_eq!(report.committed, 2);
        assert_eq!(report.skipped, 0);
        assert_eq!(sink.events[0].3, "before \u{fffd} after");
        assert_eq!(sink.events[1].3, "next");
    }

    #[test]
    fn parse_maps_user_and_model_sources_and_skips_system() {
        let adapter = AntigravityAdapter::new();
        let mut sink = RecordingSink { events: Vec::new() };
        let report = adapter
            .parse(transcript_fixture().as_bytes(), &mut sink)
            .unwrap();
        assert_eq!(report.committed, 2);
        assert_eq!(sink.events.len(), 2);
        assert_eq!(sink.events[0].0, 0);
        assert!(
            sink.events[0].1.starts_with("step0-"),
            "{}",
            sink.events[0].1
        );
        assert_eq!(sink.events[0].2, "user");
        assert_eq!(sink.events[0].3, "build the project");
        assert_eq!(sink.events[1].0, 1);
        assert!(
            sink.events[1].1.starts_with("step2-"),
            "{}",
            sink.events[1].1
        );
        assert_eq!(sink.events[1].2, "assistant");
        assert_eq!(sink.events[1].3, "plan accepted\n\ndraft plan\n\nview_file");
        // A history dump is context, not a message, and is counted.
        assert!(sink.events.iter().all(|e| e.2 != "system"));
        assert!(
            report
                .diagnostics
                .contains(&"steps not indexed: SYSTEM/CONVERSATION_HISTORY x1".to_string()),
            "{:?}",
            report.diagnostics
        );
        // Identity is not fabricated: no native id, limitation in diagnostics.
        assert!(report.session_native_id.is_none());
    }

    fn parse_events(transcript: &str) -> (Vec<RecordedEvent>, ParseReport) {
        let mut sink = RecordingSink { events: Vec::new() };
        let report = AntigravityAdapter::new()
            .parse(transcript.as_bytes(), &mut sink)
            .unwrap();
        (sink.events, report)
    }

    #[test]
    fn a_model_step_keeps_content_thinking_and_every_tool_call_argument() {
        let step = r#"{"step_index":3,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-07-03T13:22:16Z","content":"answer text","thinking":"reasoning text","tool_calls":[{"name":"run_command","args":{"CommandLine":"cargo build --release","WaitMsBeforeAsync":500,"BypassSandbox":true}},{"name":"edit_file","args":{"Path":"src/a.rs","Edits":[{"Target":"old text","Replacement":"new text"}]}}]}"#;
        let (events, _) = parse_events(&format!("{step}\n"));
        assert_eq!(events.len(), 1);
        let text = &events[0].3;
        assert!(
            text.starts_with("answer text\n\nreasoning text\n\nrun_command\n"),
            "{text}"
        );
        for needle in [
            "cargo build --release",
            "edit_file",
            "src/a.rs",
            "old text",
            "new text",
        ] {
            assert!(text.contains(needle), "{needle} missing from {text}");
        }
        assert!(!text.contains("500") && !text.contains("true"), "{text}");
    }

    #[test]
    fn a_step_with_only_tool_calls_is_indexed() {
        let step = r#"{"step_index":4,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-07-03T13:22:17Z","tool_calls":[{"name":"view_file","args":{"AbsolutePath":"/work/a.rs"}}]}"#;
        let (events, report) = parse_events(&format!("{step}\n"));
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].3, "view_file\n/work/a.rs");
        assert_eq!(report.committed, 1);
    }

    #[test]
    fn a_step_with_malformed_tool_calls_adds_no_text_and_is_not_an_error() {
        let step = r#"{"step_index":5,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-07-03T13:22:18Z","content":"kept","tool_calls":"not a list"}"#;
        let (events, report) = parse_events(&format!("{step}\n"));
        assert_eq!(events[0].3, "kept");
        assert_eq!(report.skipped, 0);
    }

    #[test]
    fn system_and_error_messages_become_system_role_messages() {
        let transcript = [
            r#"{"step_index":0,"source":"SYSTEM","type":"SYSTEM_MESSAGE","status":"DONE","created_at":"2026-07-03T13:22:14Z","content":"system notice"}"#,
            r#"{"step_index":1,"source":"SYSTEM","type":"ERROR_MESSAGE","status":"DONE","created_at":"2026-07-03T13:22:15Z","error":"quota exceeded"}"#,
            r#"{"step_index":2,"source":"SYSTEM","type":"ERROR_MESSAGE","status":"DONE","created_at":"2026-07-03T13:22:16Z","content":"failed to run","error":"failed to run"}"#,
            r#"{"step_index":3,"source":"SYSTEM_SDK","type":"SYSTEM_MESSAGE","status":"DONE","created_at":"2026-07-03T13:22:17Z","content":"sdk notice"}"#,
            r#"{"step_index":4,"source":"SYSTEM","type":"CHECKPOINT","status":"DONE","created_at":"2026-07-03T13:22:18Z","content":"summary of earlier work"}"#,
            r#"{"step_index":5,"source":"SYSTEM_SDK","type":"EPHEMERAL_MESSAGE","status":"DONE","created_at":"2026-07-03T13:22:19Z","content":"ephemeral"}"#,
            r#"{"step_index":6,"source":"SYSTEM","type":"CHECKPOINT","status":"DONE","created_at":"2026-07-03T13:22:20Z","content":"another"}"#,
        ]
        .join("\n");
        let (events, report) = parse_events(&format!("{transcript}\n"));
        let seen: Vec<(&str, &str)> = events
            .iter()
            .map(|event| (event.2.as_str(), event.3.as_str()))
            .collect();
        assert_eq!(
            seen,
            vec![
                ("system", "system notice"),
                ("system", "quota exceeded"),
                ("system", "failed to run"),
                ("system", "sdk notice"),
            ]
        );
        assert!(
            report.diagnostics.contains(
                &"steps not indexed: SYSTEM/CHECKPOINT x2, SYSTEM_SDK/EPHEMERAL_MESSAGE x1"
                    .to_string()
            ),
            "{:?}",
            report.diagnostics
        );
    }

    #[test]
    fn a_step_keeps_one_id_when_only_its_secondary_fields_are_cut() {
        let full = r#"{"step_index":7,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-07-03T13:22:21Z","content":"same content","thinking":"long reasoning in full","tool_calls":[{"name":"run_command","args":{"CommandLine":"a very long command in full"}}]}"#;
        let cut = r#"{"step_index":7,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-07-03T13:22:21Z","content":"same content","thinking":"long reasoning\n<truncated 4 chars>\nin full","tool_calls":[{"name":"run_command","args":{"CommandLine":"a very\n<truncated 9 chars>\nin full"}}],"truncated_fields":["thinking","tool_calls"]}"#;
        assert_eq!(
            step_ids(&format!("{full}\n")),
            step_ids(&format!("{cut}\n"))
        );
    }

    #[test]
    fn steps_that_list_cut_fields_are_counted() {
        let cut = r#"{"step_index":1,"source":"MODEL","type":"GENERIC","status":"DONE","created_at":"2026-07-03T13:22:21Z","content":"a\n<truncated 4 chars>\nb","truncated_fields":["content"]}"#;
        let empty_list = r#"{"step_index":2,"source":"MODEL","type":"GENERIC","status":"DONE","created_at":"2026-07-03T13:22:22Z","content":"whole","truncated_fields":[]}"#;
        let plain = r#"{"step_index":3,"source":"MODEL","type":"GENERIC","status":"DONE","created_at":"2026-07-03T13:22:23Z","content":"whole too"}"#;
        let mut sink = RecordingSink { events: Vec::new() };
        let report = AntigravityAdapter::new()
            .parse(
                format!("{cut}\n{empty_list}\n{plain}\n").as_bytes(),
                &mut sink,
            )
            .unwrap();
        assert_eq!(report.committed, 3);
        assert_eq!(report.truncated_fields, 1);
    }

    fn step_ids(transcript: &str) -> Vec<String> {
        let mut sink = RecordingSink { events: Vec::new() };
        AntigravityAdapter::new()
            .parse(transcript.as_bytes(), &mut sink)
            .unwrap();
        sink.events.into_iter().map(|event| event.1).collect()
    }

    fn model_step(step: u64, created_at: &str, content: &str) -> String {
        format!(
            "{{\"step_index\":{step},\"source\":\"MODEL\",\"type\":\"GENERIC\",\"status\":\"DONE\",\"created_at\":\"{created_at}\",\"content\":{}}}\n",
            serde_json::to_string(content).unwrap()
        )
    }

    #[test]
    fn truncated_and_full_forms_of_a_step_share_one_id() {
        // transcript.jsonl keeps 2048 characters at each end around a marker line.
        let full = format!(
            "{}{}{}",
            "a".repeat(2048),
            "m".repeat(9000),
            "z".repeat(2048)
        );
        let truncated = format!(
            "{}\n<truncated 9000 chars>\n{}",
            "a".repeat(2048),
            "z".repeat(2048)
        );
        let t = "2026-07-03T13:22:16Z";
        assert_eq!(
            step_ids(&model_step(12, t, &truncated)),
            step_ids(&model_step(12, t, &full))
        );
    }

    #[test]
    fn steps_that_differ_get_distinct_ids() {
        let t = "2026-07-03T13:22:16Z";
        let base = step_ids(&model_step(3, t, "same text"));
        assert_ne!(base, step_ids(&model_step(4, t, "same text")), "step index");
        assert_ne!(
            base,
            step_ids(&model_step(3, "2026-07-03T13:22:17Z", "same text")),
            "timestamp"
        );
        assert_ne!(base, step_ids(&model_step(3, t, "other text")), "text");
        let long = |end: &str| format!("{}{end}", "a".repeat(3000));
        assert_ne!(
            step_ids(&model_step(3, t, &long("x"))),
            step_ids(&model_step(3, t, &long("y"))),
            "text tail"
        );
    }

    #[test]
    fn step_id_edges_are_cut_on_character_boundaries() {
        let text = "\u{4e2d}".repeat(1000);
        let ids = step_ids(&model_step(1, "2026-07-03T13:22:16Z", &text));
        assert_eq!(ids.len(), 1);
        assert!(ids[0].starts_with("step1-"));
    }

    #[test]
    fn a_step_without_an_index_has_no_native_id() {
        let line = "{\"source\":\"MODEL\",\"content\":\"hello\"}\n";
        assert_eq!(step_ids(line), vec![String::new()]);
    }

    #[test]
    fn parse_uses_thinking_when_content_is_empty() {
        let adapter = AntigravityAdapter::new();
        let fixture = r#"{"step_index":0,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-07-03T13:22:16Z","thinking":"internal reasoning only"}
"#;
        let mut sink = RecordingSink { events: Vec::new() };
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 1);
        assert_eq!(sink.events[0].2, "assistant");
        assert_eq!(sink.events[0].3, "internal reasoning only");
    }

    #[test]
    fn parse_skips_empty_steps() {
        let adapter = AntigravityAdapter::new();
        let fixture = r#"{"step_index":0,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE"}
{"step_index":1,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","content":"real request"}
"#;
        let mut sink = RecordingSink { events: Vec::new() };
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 1);
        assert_eq!(sink.events[0].3, "real request");
    }

    #[test]
    fn parse_skips_invalid_json_lines() {
        let adapter = AntigravityAdapter::new();
        let fixture = "not json\n{\"step_index\":0,\"source\":\"USER_EXPLICIT\",\"type\":\"USER_INPUT\",\"status\":\"DONE\",\"content\":\"ok\"}\n";
        let mut sink = RecordingSink { events: Vec::new() };
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 1);
        assert_eq!(report.skipped, 1);
        assert!(!report.diagnostics.is_empty());
    }

    #[test]
    fn parse_carries_valid_timestamps_and_drops_invalid_ones() {
        let adapter = AntigravityAdapter::new();
        let fixture = r#"{"step_index":0,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","created_at":"not-a-timestamp","content":"first"}
{"step_index":1,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-07-03T13:22:16.5Z","content":"second"}
"#;
        let mut sink = RecordingSink { events: Vec::new() };
        adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(sink.events[0].4, None);
        assert_eq!(sink.events[1].4.as_deref(), Some("2026-07-03T13:22:16.5Z"));
    }

    #[test]
    fn parse_emits_once_per_conversational_step() {
        let adapter = AntigravityAdapter::new();
        let mut sink = RecordingSink { events: Vec::new() };
        let report = adapter
            .parse(transcript_fixture().as_bytes(), &mut sink)
            .unwrap();
        // Exactly one event per committed message; no duplicates.
        assert_eq!(report.committed, sink.events.len());
    }

    #[test]
    fn parse_passes_noise_shaped_user_text_through_verbatim() {
        // 钉住测试：Antigravity transcript.jsonl 没有 system-reminder / AGENTS.md /
        // 环境上下文等注入概念（USER_EXPLICIT 的 content 就是用户原文；系统
        // 注入走 source:"SYSTEM" 的记录类型，已在类型层排除）。形似噪声的文本
        // 必须逐字透传，防止将来把别家格式的过滤规则盲目搬来造成 silent drift。
        let adapter = AntigravityAdapter::new();
        let fixture = r##"{"step_index":0,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","content":"<system-reminder>reminder text</system-reminder>"}
{"step_index":1,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","content":"# AGENTS.md instructions"}
"##;
        let mut sink = RecordingSink { events: Vec::new() };
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 2);
        assert_eq!(report.skipped, 0);
        assert_eq!(
            sink.events[0].3,
            "<system-reminder>reminder text</system-reminder>"
        );
        assert_eq!(sink.events[1].3, "# AGENTS.md instructions");
    }
}
