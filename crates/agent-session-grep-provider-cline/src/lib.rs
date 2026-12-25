//! Cline provider adapter.
//!
//! Parses Cline's `api_conversation_history.json` format: a JSON array of
//! message objects with `role` (user/assistant) and `content`. Unlike JSONL
//! providers, Cline uses a single JSON array file per task.
//!
//! Format evidence: ctx (Apache-2.0) provider-support-matrix.json confirms
//! `cline_task_directory_json` source_format with
//! `api_conversation_history.json`, `ui_messages.json`, `context_history.json`,
//! `task_metadata.json` in task directories under CLINE_DATA_DIR/tasks/*/
//! and ~/.cline/data/tasks/*/.

use agent_session_grep_ports::json_stream::{Visit, stream_json_array};
use agent_session_grep_ports::{
    AdapterManifest, CanonicalEventSink, Confidence, MessageEvent, ParseReport, ProbeResult,
    ProviderAdapter, ProviderError, ReadOnlySource, STREAM_RECORD_MAX_BYTES, SliceSource,
    manifest_for,
};

/// Variant id surfaced in probe results.
const VARIANT_ID: &str = "cline/api-conversation-history-v1";

/// Records the probe examines.
const PROBE_SAMPLE_RECORDS: usize = 8;

/// Cline adapter: parses `api_conversation_history.json` (JSON array of messages).
pub struct ClineAdapter;

impl ClineAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ClineAdapter {
    fn default() -> Self {
        Self::new()
    }
}

/// Minimal deserialization target for a Cline message record.
#[derive(serde::Deserialize)]
struct ClineMessage {
    #[serde(default)]
    role: String,
    #[serde(default)]
    content: Option<serde_json::Value>,
    #[serde(default)]
    timestamp: Option<serde_json::Value>,
}

impl ProviderAdapter for ClineAdapter {
    fn provider_id(&self) -> &str {
        "cline"
    }

    fn manifest(&self) -> AdapterManifest {
        manifest_for(
            self.provider_id(),
            Some(1),
            &[
                "no session id in the JSON array file; session_native_id is left unset",
                "no byte spans (whole-file JSON array); native message ids are not preserved (ids are derived, not native)",
                "the array is read one record at a time with no total size cap; a truncated or damaged document indexes its complete leading records and reports the rest in a diagnostic",
            ],
        )
    }

    fn probe(&self, bytes: &[u8]) -> Result<ProbeResult, ProviderError> {
        self.probe_source(&SliceSource::new(bytes))
    }

    fn probe_source(&self, source: &dyn ReadOnlySource) -> Result<ProbeResult, ProviderError> {
        let mut matched = Vec::new();
        let unmatched = Vec::new();

        // Cline is a JSON array (not JSONL); the first records decide.
        let mut sample: Vec<serde_json::Value> = Vec::new();
        let end = stream_json_array(
            source,
            None,
            &[],
            STREAM_RECORD_MAX_BYTES,
            &mut |_, _, record| {
                sample.push(record);
                Ok(if sample.len() < PROBE_SAMPLE_RECORDS {
                    Visit::Continue
                } else {
                    Visit::Stop
                })
            },
        )?;
        if sample.is_empty() {
            return Err(ProviderError::AmbiguousVariant(match end.problem {
                Some(problem) => format!("not a JSON array: {problem}"),
                None => "empty array: no messages to probe".into(),
            }));
        }

        let mut json_records = 0usize;
        let mut conversational = 0usize;
        let mut has_role_field = 0usize;

        for record in &sample {
            json_records += 1;
            if let Some(role) = record.get("role").and_then(serde_json::Value::as_str) {
                has_role_field += 1;
                if matches!(role, "user" | "assistant") {
                    conversational += 1;
                }
            }
        }

        matched.push(format!("{json_records} sampled records are valid JSON"));

        // Cline is distinct: JSON array with role/content. Refuse if no
        // role field present (could be a different JSON array format).
        if has_role_field == 0 {
            return Err(ProviderError::AmbiguousVariant(
                "no records with a `role` field found in sampled array".into(),
            ));
        }

        let confidence = if conversational > 0 {
            matched.push(format!(
                "{conversational} conversational messages (user/assistant)"
            ));
            Confidence::Confirmed
        } else {
            matched.push(format!("{has_role_field} records with role field"));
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
        self.parse_source(&SliceSource::new(bytes), sink)
    }

    fn parse_source(
        &self,
        source: &dyn ReadOnlySource,
        sink: &mut dyn CanonicalEventSink,
    ) -> Result<ParseReport, ProviderError> {
        let mut report = ParseReport::default();
        let mut seq: u32 = 0;

        let end = stream_json_array(
            source,
            None,
            &[],
            STREAM_RECORD_MAX_BYTES,
            &mut |_, idx, record| {
                let rec: ClineMessage = match serde_json::from_value(record) {
                    Ok(r) => r,
                    Err(e) => {
                        report.skipped += 1;
                        report
                            .diagnostics
                            .push(format!("record {idx}: invalid shape, skipped ({e})"));
                        return Ok(Visit::Continue);
                    }
                };

                let role = rec.role.as_str();
                if !matches!(role, "user" | "assistant") {
                    return Ok(Visit::Continue);
                }

                let content = rec.content.as_ref().unwrap_or(&serde_json::Value::Null);
                let text = cline_content_text(content);
                if text.trim().is_empty() {
                    return Ok(Visit::Continue);
                }

                let timestamp = rec
                    .timestamp
                    .as_ref()
                    .and_then(|v| v.as_str())
                    .or_else(|| rec.timestamp.as_ref().and_then(|v| v.as_i64().map(|_| "")));

                sink.emit_message(MessageEvent {
                    session: None,
                    seq,
                    native_id: "",
                    parent_native_id: None,
                    role,
                    text: &text,
                    timestamp,
                    is_sidechain: false,
                    // Cline is a single JSON array, not a line-delimited format: the
                    // adapter cannot attribute a byte range to one message without
                    // byte-level JSON parsing. Emitting array-index pseudo-spans
                    // would violate the span contract (byte offsets into the source),
                    // so span is left None (capability.rs `source_span: unsupported`).
                    span: None,
                })
                .map_err(|e| ProviderError::StructuralFatal(e.to_string()))?;
                seq += 1;
                report.committed += 1;
                Ok(Visit::Continue)
            },
        )?;

        if let Some(problem) = end.problem {
            if end.elements == 0 {
                return Err(ProviderError::StructuralFatal(format!(
                    "not a JSON array: {problem}"
                )));
            }
            report.skipped += 1;
            report.diagnostics.push(format!(
                "{problem}: the {} complete records before it are indexed, the rest of the document is not",
                end.elements
            ));
        }

        Ok(report)
    }
}

/// Extract text from Cline message content.
///
/// Content can be a string or an array of content parts.
fn cline_content_text(content: &serde_json::Value) -> String {
    match content {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Array(blocks) => {
            let mut buf = String::new();
            for block in blocks {
                if let Some(t) = block.get("text").and_then(serde_json::Value::as_str) {
                    if !buf.is_empty() {
                        buf.push('\n');
                    }
                    buf.push_str(t);
                }
            }
            buf
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_matches_provider_matrix() {
        let adapter = ClineAdapter::new();
        let manifest = adapter.manifest();
        assert_eq!(manifest.provider_id, adapter.provider_id());
        assert_eq!(manifest.supported_variants, vec![VARIANT_ID.to_string()]);
        assert_eq!(manifest.capabilities.provider_id, adapter.provider_id());
        assert_eq!(manifest.capabilities.variant_id, VARIANT_ID);
        assert!(manifest.last_certified_targets.is_empty());
        assert_eq!(manifest.fixture_revision, Some(1));
    }

    struct CountSink {
        count: usize,
    }
    impl CanonicalEventSink for CountSink {
        fn emit_message(
            &mut self,
            _event: MessageEvent<'_>,
        ) -> agent_session_grep_ports::PortResult<()> {
            self.count += 1;
            Ok(())
        }
    }

    #[test]
    fn probe_rejects_empty_input() {
        let adapter = ClineAdapter::new();
        assert!(adapter.probe(b"").is_err());
    }

    #[test]
    fn probe_rejects_non_json() {
        let adapter = ClineAdapter::new();
        assert!(adapter.probe(b"not json at all").is_err());
    }

    #[test]
    fn probe_rejects_json_object_not_array() {
        let adapter = ClineAdapter::new();
        assert!(adapter.probe(b"{\"role\":\"user\"}").is_err());
    }

    #[test]
    fn probe_rejects_empty_array() {
        let adapter = ClineAdapter::new();
        assert!(adapter.probe(b"[]").is_err());
    }

    #[test]
    fn probe_confirms_cline_json_array() {
        let adapter = ClineAdapter::new();
        let fixture = r#"[{"role":"user","content":"hello"},{"role":"assistant","content":"hi"}]"#;
        let result = adapter.probe(fixture.as_bytes()).unwrap();
        assert_eq!(result.variant_id, VARIANT_ID);
        assert_eq!(result.confidence, Confidence::Confirmed);
    }

    #[test]
    fn probe_rejects_array_without_role() {
        let adapter = ClineAdapter::new();
        let fixture = r#"[{"foo":"bar"},{"baz":"qux"}]"#;
        assert!(adapter.probe(fixture.as_bytes()).is_err());
    }

    #[test]
    fn parse_extracts_messages() {
        let adapter = ClineAdapter::new();
        let fixture = r#"[{"role":"user","content":"hello world"},{"role":"assistant","content":"hi there"}]"#;
        let mut sink = CountSink { count: 0 };
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(sink.count, 2);
        assert_eq!(report.committed, 2);
    }

    #[test]
    fn parse_skips_non_conversational_roles() {
        let adapter = ClineAdapter::new();
        let fixture =
            r#"[{"role":"system","content":"system msg"},{"role":"user","content":"real msg"}]"#;
        let mut sink = CountSink { count: 0 };
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 1);
    }

    #[test]
    fn parse_handles_array_content() {
        let adapter = ClineAdapter::new();
        let fixture = r#"[{"role":"assistant","content":[{"type":"text","text":"part1"},{"type":"text","text":"part2"}]}]"#;
        let mut sink = CountSink { count: 0 };
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 1);
    }

    #[test]
    fn parse_skips_empty_content() {
        let adapter = ClineAdapter::new();
        let fixture = r#"[{"role":"user","content":""},{"role":"assistant","content":"real"}]"#;
        let mut sink = CountSink { count: 0 };
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 1);
    }

    struct TextSink {
        texts: Vec<String>,
    }
    impl CanonicalEventSink for TextSink {
        fn emit_message(
            &mut self,
            event: MessageEvent<'_>,
        ) -> agent_session_grep_ports::PortResult<()> {
            self.texts.push(event.text.to_string());
            Ok(())
        }
    }

    #[test]
    fn truncated_array_indexes_the_complete_leading_elements() {
        let adapter = ClineAdapter::new();
        let fixture = r#"[{"role":"user","content":"first"},{"role":"assistant","content":"second"},{"role":"user","content":"thi"#;
        let source = agent_session_grep_ports::SliceSource::new(fixture.as_bytes());
        assert_eq!(
            adapter.probe_source(&source).unwrap().confidence,
            Confidence::Confirmed
        );
        let mut sink = TextSink { texts: vec![] };
        let report = adapter.parse_source(&source, &mut sink).unwrap();
        assert_eq!(sink.texts, vec!["first".to_string(), "second".to_string()]);
        assert_eq!(report.committed, 2);
        assert_eq!(report.skipped, 1);
        assert!(
            report.diagnostics.iter().any(|d| d.contains("ends early")),
            "{:?}",
            report.diagnostics
        );
    }

    #[test]
    fn array_without_a_complete_element_is_still_refused() {
        let adapter = ClineAdapter::new();
        let source = agent_session_grep_ports::SliceSource::new(br#"[{"role":"user","con"#);
        let mut sink = TextSink { texts: vec![] };
        assert!(matches!(
            adapter.parse_source(&source, &mut sink),
            Err(ProviderError::StructuralFatal(_))
        ));
    }

    #[test]
    fn document_above_the_old_source_cap_is_streamed() {
        let adapter = ClineAdapter::new();
        let filler = "x".repeat(1024 * 1024);
        let count = 34;
        let elements: Vec<String> = (0..count)
            .map(|i| format!(r#"{{"role":"user","content":"{i} {filler}"}}"#))
            .collect();
        let document = format!("[{}]", elements.join(","));
        assert!(
            document.len() as u64 > agent_session_grep_ports::JSON_FAMILY_MAX_SOURCE_BYTES,
            "fixture must exceed the old cap"
        );
        let source = agent_session_grep_ports::SliceSource::new(document.as_bytes());
        assert_eq!(
            adapter.probe_source(&source).unwrap().confidence,
            Confidence::Confirmed
        );
        let mut sink = CountSink { count: 0 };
        let report = adapter.parse_source(&source, &mut sink).unwrap();
        assert_eq!(sink.count, count);
        assert_eq!(report.committed, count);
        assert_eq!(report.skipped, 0);
    }

    #[test]
    fn invalid_utf8_inside_an_element_is_replaced_not_refused() {
        let adapter = ClineAdapter::new();
        let mut fixture = br#"[{"role":"user","content":"bad "#.to_vec();
        fixture.push(0xff);
        fixture.extend_from_slice(br#" byte"}]"#);
        let source = agent_session_grep_ports::SliceSource::new(&fixture);
        let mut sink = TextSink { texts: vec![] };
        let report = adapter.parse_source(&source, &mut sink).unwrap();
        assert_eq!(report.committed, 1);
        assert_eq!(sink.texts, vec!["bad \u{fffd} byte".to_string()]);
    }

    #[test]
    fn parse_passes_noise_shaped_user_text_through_verbatim() {
        // 钉住测试：Cline 的 api_conversation_history.json 没有 system-reminder /
        // AGENTS.md / 环境上下文等注入概念（系统层走 role:"system"，已被角色门
        // 跳过）。形似噪声的 user 文本必须逐字透传，防止将来把别家格式的过滤
        // 规则盲目搬来造成 silent drift。
        let adapter = ClineAdapter::new();
        let fixture = r##"[{"role":"user","content":"<system-reminder>reminder text</system-reminder>"},{"role":"user","content":"# AGENTS.md instructions"}]"##;
        let mut sink = TextSink { texts: vec![] };
        let report = adapter.parse(fixture.as_bytes(), &mut sink).unwrap();
        assert_eq!(report.committed, 2);
        assert_eq!(report.skipped, 0);
        assert_eq!(
            sink.texts,
            vec![
                "<system-reminder>reminder text</system-reminder>".to_string(),
                "# AGENTS.md instructions".to_string(),
            ]
        );
    }
}
