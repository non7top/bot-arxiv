//! Human renderer: projects a success result into human-readable text lines (no envelope, no colour).
//!
//! See `.trellis/tasks/07-26-human-robot-protocol/design.md` section 2.
//! search/list/get/show/context/status/providers each have a dedicated layout, sync and ingest have a
//! statistics layout, and every other command (index/index.rebuild/doctor/config.paths and unknown ones)
//! shares one sorted `key: value` fallback path. Constraints: no colour, no new dependencies; no input
//! may panic - a missing or malformed field degrades to a `?` placeholder or empty-state wording; every
//! returned element is a single line of printable text with no trailing blank line.

use crate::protocol::{Outcome, Page};
use serde_json::Value;

/// Maximum characters of a `list` payload preview (design section 2).
const LIST_PREVIEW_CHARS: usize = 60;
/// Maximum characters of a `context` message text preview (design section 2).
const CONTEXT_TEXT_CHARS: usize = 80;
/// Maximum characters of a `search` hit text preview (fix from the 10-role usability test: with only
/// UUID+score a newcomer cannot tell which hit is useful).
const SNIPPET_PREVIEW_CHARS: usize = 120;
/// Context characters kept left of the hit start in a `search` hit preview. The application `text`
/// window defaults to 2000 characters with the anchor near 1/3, so a plain prefix preview would still miss the hit.
const SNIPPET_ANCHOR_LEFT_CONTEXT: usize = 40;

/// Renders a success result as human-readable lines (no envelope, no colour).
///
/// `data` is the JSON shape that main.rs `render()` builds for each command (frozen in child 3).
/// `outcome` only marks partial as a fallback when `data` lacks truncation metadata; `data.truncation`
/// and `page` are authoritative for truncation and continuation hints.
pub fn render_success(command: &str, outcome: Outcome, data: &Value, page: &Page) -> Vec<String> {
    match command {
        "search" => {
            let mut lines = render_search(data);
            push_footer(&mut lines, outcome, data, page);
            lines
        }
        "list" => {
            let mut lines = render_list(data);
            push_footer(&mut lines, outcome, data, page);
            lines
        }
        "sessions" => {
            let mut lines = render_sessions(data);
            push_footer(&mut lines, outcome, data, page);
            lines
        }
        "context" => {
            let mut lines = render_context(data);
            push_footer(&mut lines, outcome, data, page);
            lines
        }
        "get" => render_get(data),
        "show" => render_show(data),
        "status" => render_status(data),
        "sync" => render_sync(data),
        "ingest" => render_ingest(data),
        "handoff" => render_handoff(data),
        "resume" => render_resume(data),
        "providers" => render_providers(data),
        "config.paths" => {
            // `config paths` reports "default locations"; directories never used are never created, so a
            // newcomer following them finds nothing (10-role usability test defect). Add one note, keep the structure stable.
            let mut lines = kv_lines(data);
            lines.push("Note: these are the default locations; a directory that was never created is simply unused, which is normal.".into());
            lines
        }
        _ => kv_lines(data),
    }
}

/// `providers`: two lines per provider showing maturity/roadmap target and the full per-field capabilities.
/// `maturity_target: null` (deferred) and an empty variant both show as a dash, so an unknown target
/// is never disguised as a current fact.
fn render_providers(data: &Value) -> Vec<String> {
    let providers = data
        .get("providers")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    if providers.is_empty() {
        return vec!["providers: none".into()];
    }

    let field = |provider: &Value, key: &str| {
        provider
            .get(key)
            .and_then(Value::as_str)
            .map(sanitize)
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| MISSING.into())
    };
    let mut lines = Vec::with_capacity(1 + providers.len() * 2);
    lines.push(format!("providers: {}", providers.len()));
    for provider in providers {
        lines.push(format!(
            "{}  maturity={}  target={}  variant={}",
            field(provider, "provider_id"),
            field(provider, "maturity"),
            field(provider, "maturity_target"),
            field(provider, "variant_id"),
        ));
        lines.push(format!(
            "  discover={} probe={} parse={} search={} context={} resume={} handoff={} tool_activity={} source_span={} incremental={}",
            field(provider, "discover"),
            field(provider, "probe"),
            field(provider, "parse"),
            field(provider, "search"),
            field(provider, "context"),
            field(provider, "resume"),
            field(provider, "handoff"),
            field(provider, "tool_activity"),
            field(provider, "source_span"),
            field(provider, "incremental"),
        ));
    }
    lines
}

/// `resume`: the dry-run preview spells out the command that would run - resumability, the full command,
/// the original working directory, the permission mode, and whether it was executed. When not
/// resumable it gives the reason and wording, and never prints an empty command line.
fn render_resume(data: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    let session = data
        .get("session_id")
        .and_then(Value::as_str)
        .map(sanitize)
        .unwrap_or_else(|| "?".into());
    let provider = data
        .get("provider_id")
        .and_then(Value::as_str)
        .map(sanitize)
        .unwrap_or_else(|| MISSING.into());
    lines.push(format!("session {session}  (provider {provider})"));

    let available = data
        .get("available")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !available {
        let reason = data
            .get("unavailable_reason")
            .and_then(Value::as_str)
            .map(sanitize)
            .unwrap_or_else(|| "no reason recorded".into());
        lines.push(format!("Cannot resume: {reason}"));
        lines.push(
            "Note: the history is still searchable; it just cannot be resumed in place.".into(),
        );
        return lines;
    }

    // `available: true` with a null command has exactly one cause: a token in the preview string
    // (the transcript-supplied working directory or session id) contains shell metacharacters and
    // cannot be shown safely under any common shell, so `format_command` in resume.rs fails closed.
    // Say so honestly instead of rendering an unreadable "?".
    let command = data
        .get("command")
        .and_then(Value::as_str)
        .map(sanitize)
        .unwrap_or_else(|| {
            "— (cannot be shown safely: the working directory or session id contains shell metacharacters; cd there manually and run the provider command yourself)"
                .into()
        });
    lines.push(format!("Command: {command}"));
    if let Some(dir) = data.get("working_directory").and_then(Value::as_str) {
        lines.push(format!("Working directory: {}", sanitize(dir)));
    }
    // The permission mode is always reported faithfully: when unverified it says "unverified" and is never silently omitted (audit P1-2).
    let permission_mode = data
        .get("permission_mode")
        .and_then(Value::as_str)
        .map(sanitize);
    let permission_verified = data
        .get("permission_mode_verified")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    match permission_mode {
        Some(mode) => lines.push(format!("Permission mode: {}", mode)),
        None if permission_verified => lines.push("Permission mode: default (no yolo/full-auto)".into()),
        None => lines.push("Permission mode: unverified (none by default; yolo/full-auto is never added automatically)".into()),
    }
    let executed = data
        .get("executed")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if executed {
        lines.push("Executed: the provider process was started and has exited.".into());
    } else if data
        .get("first_run_preview")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        lines.push("First use: preview was forced and nothing was run (--yes was ignored). Run resume --yes again to confirm and actually execute.".into());
    } else {
        lines.push("dry-run: nothing was run. Add --yes to actually resume.".into());
    }
    lines
}

/// `handoff`: projects the handoff pack into readable sections - pack metadata, matched
/// sessions, original-text evidence, inference, and budget/truncation state.
/// Any missing field degrades to `?` or empty-state wording (same constraint as the other renderers).
fn render_handoff(data: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    let pack_id = data
        .get("pack_id")
        .and_then(Value::as_str)
        .map(sanitize)
        .unwrap_or_else(|| "?".into());
    let created_at = data
        .get("created_at")
        .and_then(Value::as_str)
        .map(sanitize)
        .unwrap_or_else(|| "?".into());
    let generation = number_text(data, "catalog_generation");
    let schema_version = data
        .get("schema_version")
        .and_then(Value::as_str)
        .unwrap_or("?");
    lines.push(format!(
        "handoff pack {pack_id} (schema {schema_version}; generation {generation})"
    ));
    lines.push(format!("created_at: {created_at}"));

    let confidence = data
        .get("confidence")
        .and_then(|c| c.get("overall"))
        .and_then(Value::as_str)
        .unwrap_or("?");
    lines.push(format!("confidence: {confidence}"));

    // Matched sessions: id + occurrences.
    let matched = data
        .get("matched_sessions")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    if matched.is_empty() {
        lines.push("matched_sessions: none".into());
    } else {
        lines.push(format!("matched_sessions: {}", matched.len()));
        for session in matched {
            let id = session
                .get("session_id")
                .and_then(Value::as_str)
                .map(sanitize)
                .unwrap_or_else(|| "?".into());
            let occurrences = session
                .get("occurrences")
                .and_then(Value::as_u64)
                .unwrap_or(1);
            lines.push(format!("  {id}  ({occurrences} occurrence(s))"));
        }
    }

    // Evidence: original text spans, one line each (truncated preview).
    let evidence = data
        .get("evidence")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    lines.push(format!("evidence: {}", evidence.len()));
    for entry in evidence {
        let text = entry
            .get("text")
            .and_then(Value::as_str)
            .map(|text| preview(text, CONTEXT_TEXT_CHARS))
            .unwrap_or_default();
        let id = entry
            .get("message_id")
            .and_then(Value::as_str)
            .map(sanitize)
            .unwrap_or_else(|| "?".into());
        lines.push(format!("  [{id}] {text}"));
    }

    // Inference: deterministic generator emits none; render honestly.
    let inference = data
        .get("inference")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    if inference.is_empty() {
        lines.push("inference: none (deterministic)".into());
    } else {
        lines.push(format!("inference: {}", inference.len()));
        for entry in inference {
            let text = entry
                .get("text")
                .and_then(Value::as_str)
                .map(|text| preview(text, CONTEXT_TEXT_CHARS))
                .unwrap_or_default();
            lines.push(format!("  {text}"));
        }
    }

    // Truncation: only surface when the pack is incomplete.
    if let Some(truncation) = data.get("truncation") {
        let truncated = truncation
            .get("truncated")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if truncated {
            let reason = truncation
                .get("reason")
                .and_then(Value::as_str)
                .unwrap_or("?");
            let dropped = truncation
                .get("dropped_count")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            lines.push(format!("truncated: reason={reason} dropped={dropped}"));
        }
    }
    lines
}

/// `search`: header `N hit(s) (generation G)` plus one `  <rank>. <id>  score <s>` line per hit;
/// when a hit has a text preview (attached by the CLI before human rendering) an indented snippet line follows;
/// zero hits give the wording `no hits` and a hint to change the keywords.
fn render_search(data: &Value) -> Vec<String> {
    if let Some(rows) = data.get("session_resume_rows").and_then(Value::as_array)
        && !rows.is_empty()
    {
        let rows: Vec<SessionResumeTableRow> = rows
            .iter()
            .map(|row| SessionResumeTableRow {
                date_ymd: row
                    .get("date")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                provider: row
                    .get("provider")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                title: row.get("title").and_then(Value::as_str).map(str::to_string),
                working_directory: row
                    .get("working_directory")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                session_id: row
                    .get("session_id")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            })
            .collect();
        let mut lines: Vec<String> = render_session_resume_table(&rows)
            .lines()
            .map(str::to_string)
            .collect();
        lines.extend(next_step_hint(data));
        return lines;
    }
    let hits = data
        .get("hits")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    if hits.is_empty() {
        return vec![
            "no hits".into(),
            "Tip: try shorter or fewer keywords (for example a single word).".into(),
        ];
    }
    let mut lines = vec![format!(
        "{} hit(s) (generation {})",
        hits.len(),
        number_text(data, "generation")
    )];
    for (index, hit) in hits.iter().enumerate() {
        let id = hit
            .get("id")
            .and_then(Value::as_str)
            .map(sanitize)
            .unwrap_or_else(|| "?".into());
        let score = hit
            .get("score")
            .and_then(Value::as_f64)
            .map(|score| format!("{score:.2}"))
            .unwrap_or_else(|| "?".into());
        lines.push(format!("  {}. {id}  score {score}", index + 1));
        // Text preview: tell at a glance whether a hit is useful; hits without a preview get no extra line.
        // Since ADR-0008 the snippet is carried by the hit's `text` field (assembled by the application
        // window built from max_snippet_chars); `snippet` is the legacy field name and is still read as a
        // fallback for the old shape. With neither, the line is omitted. The window can be much longer than
        // the preview limit (default 2000 characters, anchor near 1/3), so the preview is moved onto the
        // earliest hit using the literal terms of why_matched (with no terms, no hit, or shorter text the
        // existing prefix behaviour is kept).
        if let Some(text) = hit
            .get("snippet")
            .or_else(|| hit.get("text"))
            .and_then(Value::as_str)
            .map(|text| {
                anchored_preview(
                    text,
                    hit.get("why_matched")
                        .and_then(Value::as_array)
                        .map(Vec::as_slice),
                    SNIPPET_PREVIEW_CHARS,
                )
            })
            && !text.is_empty()
        {
            lines.push(format!("     {text}"));
        }
    }
    lines
}

/// The "next step" hint after the frozen five-column session table.
///
/// `Session ID` in the table is the **provider-native** id (the one resume needs); none of
/// `context`/`show`/`get-message` accept it - `context <native id>` exits 2 with
/// `not a valid session id`. Yet the data flow promised by `--help` is
/// `search -> show <msg_id> -> context <ses_id>`: in human mode a table alone would break that
/// path at the first step. So after the table we add copy-pasteable wire-id commands (taken from
/// the most relevant hit, the same source as the table's relevance order). A response without wire ids
/// gets no hint and no invented id.
fn next_step_hint(data: &Value) -> Vec<String> {
    let Some(top) = data
        .get("hits")
        .and_then(Value::as_array)
        .and_then(|hits| hits.first())
    else {
        return Vec::new();
    };
    let session = top.get("session_id").and_then(Value::as_str).map(sanitize);
    let message = top.get("id").and_then(Value::as_str).map(sanitize);
    let mut lines = Vec::new();
    if session.is_some() || message.is_some() {
        lines.push("Next steps (the Session ID in the table is for resume; use the wire ids below to expand the text):".into());
    }
    if let Some(session) = session {
        lines.push(format!("  context {session}"));
    }
    if let Some(message) = message {
        lines.push(format!("  show {message}"));
    }
    lines
}

/// `list`: header `N entries (generation G)` plus one `  <id>  <payload preview>` line per entry;
/// session entries that carry a derived title (#6) use `  <id>  <title>` instead; zero entries give
/// the wording `catalog is empty`.
fn render_list(data: &Value) -> Vec<String> {
    let entries = data
        .get("entries")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    if entries.is_empty() {
        return vec!["catalog is empty".into()];
    }
    let mut lines = vec![format!(
        "{} entries (generation {})",
        entries.len(),
        number_text(data, "generation")
    )];
    for entry in entries {
        let id = entry
            .get("id")
            .and_then(Value::as_str)
            .map(sanitize)
            .unwrap_or_else(|| "?".into());
        // Derived title (#6, schema v13): session entries with a title show it directly (easier to read
        // than a raw payload preview); entries without a title key keep the existing payload preview line.
        if let Some(title) = entry.get("title").and_then(Value::as_str).map(sanitize) {
            lines.push(format!("  {id}  {title}"));
            continue;
        }
        let payload = entry
            .get("payload")
            .and_then(Value::as_str)
            .map(|payload| preview(payload, LIST_PREVIEW_CHARS))
            .unwrap_or_else(|| "?".into());
        lines.push(format!("  {id}  {payload}"));
    }
    lines
}

/// `sessions`: one line per session, newest activity first. Unknown fields show a dash.
fn render_sessions(data: &Value) -> Vec<String> {
    let sessions = data
        .get("sessions")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    if sessions.is_empty() {
        return vec!["no sessions".into()];
    }
    let text = |session: &Value, key: &str| {
        session
            .get(key)
            .and_then(Value::as_str)
            .map(sanitize)
            .unwrap_or_else(|| "-".into())
    };
    let mut lines = vec![format!(
        "{} sessions (generation {})",
        sessions.len(),
        number_text(data, "generation")
    )];
    for session in sessions {
        let count = session
            .get("message_count")
            .and_then(Value::as_u64)
            .map_or_else(|| "-".to_string(), |count| count.to_string());
        lines.push(format!(
            "  {}  {}  {}  {} msgs  {}  {}",
            text(session, "last_timestamp"),
            text(session, "provider"),
            text(session, "id"),
            count,
            text(session, "repo"),
            text(session, "title"),
        ));
    }
    lines
}

/// `get`: the payload string is printed line by line as-is (trailing blank lines are dropped so there is
/// no trailing empty line); null or missing -> `not found`.
fn render_get(data: &Value) -> Vec<String> {
    match data.get("payload") {
        None | Some(Value::Null) => vec!["not found".into()],
        Some(Value::String(payload)) => {
            let mut lines: Vec<String> = payload.lines().map(str::to_string).collect();
            while lines.last().is_some_and(|line| line.trim().is_empty()) {
                lines.pop();
            }
            lines
        }
        Some(other) => vec![value_inline(other)],
    }
}

/// `show`: a message entity (payload with `role`/`text`) shows only the fields a newcomer cares about
/// (role/text/timestamp/session); internal structure (span/placement/fingerprint) is left to json mode -
/// newcomers faced with a wall of internal fields do not know where to start (10-role usability test
/// defect). Container entities such as sessions/documents lack those fields and fall back to the generic
/// top-level `key: value` layout: no message projection, no `?` filler, no invented `context` hint.
/// null or missing -> `not found`.
fn render_show(data: &Value) -> Vec<String> {
    match data.get("entity") {
        None | Some(Value::Null) => vec!["not found".into()],
        Some(entity) if is_message_entity(entity) => {
            let role = entity
                .get("role")
                .and_then(Value::as_str)
                .map(sanitize)
                .unwrap_or_else(|| "?".into());
            let timestamp = entity
                .get("timestamp")
                .and_then(Value::as_str)
                .map(sanitize)
                .unwrap_or_else(|| "?".into());
            let session = entity.get("session").and_then(Value::as_str).map(sanitize);
            let text = entity
                .get("text")
                .and_then(Value::as_str)
                .map(sanitize)
                .unwrap_or_else(|| "?".into());
            let mut lines = vec![
                format!("role: {role}"),
                format!("timestamp: {timestamp}"),
                format!("session: {}", session.as_deref().unwrap_or("?")),
                format!("text: {text}"),
            ];
            // When the session reference is unknown the `context <session>` hint cannot be run, so it is not rendered.
            if session.is_some() {
                lines.push(
                    "Use context <session> to expand the full context of this session.".into(),
                );
            }
            lines
        }
        Some(entity) => kv_lines(entity),
    }
}

/// Message entity test: a message payload always carries `role` (the non-JSON fallback shape is
/// `role`/`text`); session/document container payloads have neither field.
fn is_message_entity(entity: &Value) -> bool {
    entity.get("role").is_some() || entity.get("text").is_some()
}

/// `context`: session header line + numbered messages (role/text come from each message payload, missing -> `?`)
/// + evidence count line `evidence: N span(s)`.
fn render_context(data: &Value) -> Vec<String> {
    let session_id = data
        .get("session_id")
        .and_then(Value::as_str)
        .map(sanitize)
        .unwrap_or_else(|| "?".into());
    let leaf = data
        .get("branch_leaf")
        .and_then(Value::as_str)
        .map(sanitize)
        .unwrap_or_else(|| "none".into());
    let mut lines = vec![format!(
        "session {session_id}  branch leaf {leaf}  (generation {})",
        number_text(data, "generation")
    )];
    let messages = data
        .get("messages")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    for (index, message) in messages.iter().enumerate() {
        let payload = message.get("payload");
        let role = payload
            .and_then(|payload| payload.get("role"))
            .and_then(Value::as_str)
            .map(sanitize)
            .unwrap_or_else(|| "?".into());
        // When truncated, give the real message wire id so the `show <id>` hint can be copied and run
        // (10-role usability test defect: context silently truncated to 80 characters with no marker,
        // and the `<id>` in the hint was only a placeholder).
        let wire_id = message
            .get("message_id")
            .or_else(|| message.get("id"))
            .and_then(Value::as_str)
            .map(sanitize);
        let text = payload
            .and_then(|payload| payload.get("text"))
            .and_then(Value::as_str)
            .map(|text| {
                if text.chars().count() > CONTEXT_TEXT_CHARS {
                    let truncated = preview(text, CONTEXT_TEXT_CHARS);
                    match &wire_id {
                        Some(wire_id) => {
                            format!("{truncated}…(truncated; use show {wire_id} for the full text)")
                        }
                        None => format!("{truncated}…(truncated)"),
                    }
                } else {
                    preview(text, CONTEXT_TEXT_CHARS)
                }
            })
            .unwrap_or_else(|| "?".into());
        lines.push(format!("  {}. [{role}] {text}", index + 1));
    }
    match data.get("evidence").and_then(Value::as_array) {
        Some(evidence) => lines.push(format!("evidence: {} span(s)", evidence.len())),
        None => lines.push("evidence: ? span(s)".into()),
    }
    lines
}

/// `status`: two lines `entities: N` + `generation: G`; when the usage projection exists a usage
/// summary line is appended (coverage marker: no usage line = the store has no provider usage facts at all);
/// when the repos key exists the repository aggregate is appended (empty list = no repo identity recorded, unknown != zero).
fn render_status(data: &Value) -> Vec<String> {
    let mut lines = vec![
        format!("entities: {}", number_text(data, "catalog_count")),
        format!("generation: {}", number_text(data, "generation")),
    ];
    if let Some(usage) = data.get("usage") {
        let sessions = usage.get("sessions").and_then(Value::as_u64).unwrap_or(0);
        if sessions == 0 {
            lines.push("usage: no provider usage records (0 sessions carry usage facts)".into());
        } else {
            let sum = |key: &str| usage.get(key).and_then(Value::as_u64).unwrap_or(0);
            lines.push(format!(
                "usage: {} session(s) input {} output {} cache_read {} (derived {} event(s))",
                sessions,
                sum("input_tokens"),
                sum("output_tokens"),
                sum("cache_read_tokens"),
                sum("derived_events"),
            ));
        }
    }
    if let Some(repos) = data.get("repos").and_then(Value::as_array) {
        if repos.is_empty() {
            lines.push(
                "repos: no repository identity records (0 sessions derived a repo slug)".into(),
            );
        } else {
            lines.push(format!("repos: {} repo(s)", repos.len()));
            for repo in repos {
                let slug = repo.get("repo_slug").and_then(Value::as_str).unwrap_or("");
                let sessions = repo.get("sessions").and_then(Value::as_u64).unwrap_or(0);
                lines.push(format!("  {slug}  {sessions} session(s)"));
            }
        }
    }
    lines
}

/// `sync`/`ingest`: field statistics + a plain-language summary. unchanged is a message count, not a file
/// count, and newcomers read 882 as a file count and get confused (10-role usability test defect); the unit is
/// labelled explicitly here, and a conclusion line says "added" or "unchanged".
fn render_sync(data: &Value) -> Vec<String> {
    let num = |key: &str| number_text(data, key);
    let mut lines = vec![
        format!(
            "sources: {} (source files scanned in this run)",
            num("sources")
        ),
        format!(
            "emitted: {} (messages newly parsed in this run)",
            num("emitted")
        ),
        format!(
            "unchanged: {} (existing messages that did not change; a message count, not a file count)",
            num("unchanged")
        ),
        format!(
            "skipped: {} (messages that could not be stored because of their format)",
            num("skipped")
        ),
        format!(
            "generation: {} (current ingest generation)",
            num("generation")
        ),
    ];
    let unchanged = data.get("unchanged").and_then(Value::as_u64);
    let emitted = data.get("emitted").and_then(Value::as_u64);
    // retained/deferred appear only when non-zero: both mean "this source was deliberately not ingested this run",
    // and silence would make users think their sessions were lost. Zero values take no space.
    if let Some(retained) = data
        .get("retained")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
    {
        lines.push(format!(
            "retained: {retained} (the source tail was cut off, probably still being written; the previous index is kept and nothing was re-ingested)"
        ));
    }
    if let Some(deferred) = data
        .get("deferred")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0)
    {
        lines.push(format!(
            "deferred: {deferred} (the source changed while being read and was skipped this run; the existing index is unchanged, sync again once writing is finished)"
        ));
    }
    // With sources == 0 (`sync --discover` found nothing) we cannot say "source files unchanged": no source was
    // scanned this run; the "name the sources explicitly" guidance comes from the warnings line, and the summary stays silent.
    if data.get("sources").and_then(Value::as_u64) != Some(0) {
        match (emitted, unchanged) {
            (Some(0), Some(_)) => {
                lines.push("Summary: no new messages (the source files did not change).".into())
            }
            (Some(e), Some(_)) => lines.push(format!("Summary: {e} new message(s).")),
            _ => {}
        }
    }
    lines
}

/// `ingest`: dedicated layout for single-file ingest. ingest parses exactly one file, so `sources` is always 1;
/// the sync statistics layout is not reused - an ingest response has no `sources` field, and the old
/// implementation rendered `sources: ?`. Only fields the response actually carries are rendered
/// (variant/source_fp/committed/diagnostics); missing fields get neither `?` nor a line.
fn render_ingest(data: &Value) -> Vec<String> {
    let mut lines = vec!["sources: 1 (source files scanned in this run)".into()];
    if let Some(variant) = data.get("variant").and_then(Value::as_str) {
        lines.push(format!("variant: {}", sanitize(variant)));
    }
    if let Some(source_fp) = data.get("source_fp").and_then(Value::as_str) {
        lines.push(format!("source_fp: {}", sanitize(source_fp)));
    }
    if let Some(committed) = data.get("committed").and_then(Value::as_u64) {
        lines.push(format!(
            "committed: {committed} (messages newly stored in this run)"
        ));
    }
    if let Some(diagnostics) = data.get("diagnostics").and_then(Value::as_u64) {
        lines.push(format!("diagnostics: {diagnostics} (parse diagnostics)"));
    }
    // Same summary line as sync; for ingest "new" is judged by committed (messages actually stored):
    // re-ingesting an unchanged file gives committed 0.
    match data.get("committed").and_then(Value::as_u64) {
        Some(0) => lines.push("Summary: no new messages (the source files did not change).".into()),
        Some(count) => lines.push(format!("Summary: {count} new message(s).")),
        None => {}
    }
    lines
}

/// Truncation and continuation hint lines. `data.truncation` is authoritative; when the metadata is missing
/// but the outcome already says partial, a `?` placeholder still exposes the truncation. The continuation line needs has_more and a token.
fn push_footer(lines: &mut Vec<String>, outcome: Outcome, data: &Value, page: &Page) {
    let truncation = data.get("truncation");
    let truncated = truncation
        .and_then(|truncation| truncation.get("truncated"))
        .and_then(Value::as_bool);
    if truncated == Some(true) {
        let reason = truncation
            .and_then(|truncation| truncation.get("reason"))
            .and_then(Value::as_str)
            .map(sanitize)
            .unwrap_or_else(|| "?".into());
        lines.push(format!("truncated: {reason}"));
    } else if truncated.is_none() && matches!(outcome, Outcome::Partial) {
        lines.push("truncated: ?".into());
    }
    if let Some(token) = page.next_cursor.as_deref().filter(|_| page.has_more) {
        // Newcomers mistake a very long cursor for an error or for a one-page result (10-role usability
        // test defect). Say explicitly that there are more results and give a full copy-pasteable command.
        lines.push(
            "More results: copy the line below to add --cursor and fetch the next page (the cursor is valid for about 15 minutes)".into(),
        );
        lines.push(format!("  --cursor {token}"));
    }
}

/// Fallback path: an object expands into `key: value` lines sorted by key (nested values as compact JSON);
/// non-object input degrades to a single inline value line. Every command without a dedicated layout shares this function.
fn kv_lines(data: &Value) -> Vec<String> {
    match data.as_object() {
        Some(map) => {
            let mut pairs: Vec<(&String, &Value)> = map.iter().collect();
            pairs.sort_by_key(|(key, _)| *key);
            pairs
                .into_iter()
                .map(|(key, value)| format!("{}: {}", sanitize(key), value_inline(value)))
                .collect()
        }
        None => vec![value_inline(data)],
    }
}

/// Single-line inline display of a value: strings come out bare (squeezed to one line), every other value
/// is compact JSON (serde_json escapes control characters, so it is naturally one line).
fn value_inline(value: &Value) -> String {
    match value {
        Value::String(text) => sanitize(text),
        other => other.to_string(),
    }
}

/// Display text of a numeric field; missing or non-numeric degrades to `?`.
fn number_text(data: &Value, key: &str) -> String {
    match data.get(key) {
        Some(Value::Number(number)) => number.to_string(),
        _ => "?".into(),
    }
}

/// Single-line preview: control characters become spaces, truncated beyond `max` characters (char-boundary safe).
fn preview(text: &str, max: usize) -> String {
    text.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(max)
        .collect()
}

/// A hit snippet (the application-assembled `text` window) can be much longer than `SNIPPET_PREVIEW_CHARS`:
/// taking a plain prefix would cut the hit off (the window is centred 2 right : 1 left, anchor near 1/3). Here the
/// literal terms of `why_matched` locate the earliest hit inside `text` and move a preview window of at most `max`
/// characters onto it: about [`SNIPPET_ANCHOR_LEFT_CONTEXT`] characters left of the hit start, shifted right until
/// the term end fits when the term is longer than `max`; with no terms, no hit, or `text` not longer than `max`
/// the existing [`preview`] prefix semantics are kept. Control characters are flattened to single lines exactly
/// as in [`preview`].
///
/// Terms come from the application's `why_matched` (literal evidence, no regex/FTS syntax); hit detection follows
/// the same rule as the application window anchor: per-character lowercase expansion mapped back to the original
/// character boundary (for example `İ`), never slicing by an offset into the expanded string.
fn anchored_preview(text: &str, why_matched: Option<&[Value]>, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        return preview(text, max);
    }
    let terms: Vec<&str> = why_matched
        .unwrap_or_default()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let Some((anchor_start, anchor_end)) = earliest_term_span(&chars, &terms) else {
        return preview(text, max);
    };
    let start = anchor_start
        .saturating_sub(SNIPPET_ANCHOR_LEFT_CONTEXT)
        .max(anchor_end.saturating_sub(max));
    let end = (start + max).min(chars.len());
    chars[start..end]
        .iter()
        .map(|value| if value.is_control() { ' ' } else { *value })
        .collect()
}

/// Earliest hit of the `why_matched` terms over the original characters of `text` (half-open range): smallest start,
/// ties broken by term order. Same rule as the application hit-window anchor (per-character lowercase
/// expansion mapped back to the original character boundary).
fn earliest_term_span(chars: &[char], terms: &[&str]) -> Option<(usize, usize)> {
    let mut lower = Vec::new();
    let mut origins = Vec::new();
    for (index, ch) in chars.iter().enumerate() {
        for folded in ch.to_lowercase() {
            lower.push(folded);
            origins.push(index);
        }
    }
    let mut best: Option<(usize, usize, usize)> = None;
    for (term_index, term) in terms.iter().enumerate() {
        let needle: Vec<char> = term.chars().flat_map(char::to_lowercase).collect();
        if needle.is_empty() || needle.len() > lower.len() {
            continue;
        }
        let Some(offset) = lower
            .windows(needle.len())
            .position(|candidate| candidate == needle.as_slice())
        else {
            continue;
        };
        let start = origins[offset];
        let end = origins[offset + needle.len() - 1] + 1;
        let found = (start, term_index, end);
        if best.is_none_or(|current| found < current) {
            best = Some(found);
        }
    }
    best.map(|(start, _, end)| (start, end))
}

/// Flatten to a single line only, no truncation.
fn sanitize(text: &str) -> String {
    preview(text, usize::MAX)
}

/// One row of the Session Resume table (human rendering only; values are assembled by main.rs and `date_ymd`
/// is already formatted as local `YYYY-MM-DD`).
pub struct SessionResumeTableRow {
    pub date_ymd: String,
    pub provider: String,
    pub title: Option<String>,
    pub working_directory: Option<String>,
    pub session_id: String,
}

/// Total target table width: after date/Provider/Session ID take their content width, title and working directory
/// share the remaining budget 35%/65%; when the budget is short the minimum column widths are kept and overflow is left to the terminal to wrap.
const TABLE_TARGET_COLS: usize = 100;
/// Minimum display width of the title column.
const TITLE_MIN_COLS: usize = 12;
/// Minimum display width of the working-directory column.
const CWD_MIN_COLS: usize = 16;
/// Display width of the ` | ` column gap.
const COL_GAP_COLS: usize = 3;
/// Placeholder for a missing value.
const MISSING: &str = "—";

/// A sanitized single-line cell (missing values already replaced by `—`).
struct PreparedResumeRow {
    date: String,
    provider: String,
    title: String,
    working_directory: String,
    session_id: String,
}

/// Renders a set of session Resume metadata as a horizontal table (ADR-0009):
/// `Date | Provider | Title | Working dir | Session ID`.
///
/// - Provider and Session ID are never truncated; an over-long title is cut at the tail (`…`), an over-long
///   working directory is folded in the middle (for example `C:/…/agent-session-grep`); missing values
///   all render as `—`; newline/tab are sanitized to spaces; CJK is aligned at display width 2.
/// - When the width is short it does not switch to a vertical layout: rows stay whole, field values are not
///   truncated, and overflow is left to the terminal to wrap.
pub fn render_session_resume_table(rows: &[SessionResumeTableRow]) -> String {
    if rows.is_empty() {
        return String::new();
    }
    let cells: Vec<PreparedResumeRow> = rows.iter().map(prepare_resume_row).collect();
    let date_width = display_width("Date")
        .max(10)
        .max(widest(&cells, |cell| &cell.date));
    let provider_width = display_width("Provider").max(widest(&cells, |cell| &cell.provider));
    let session_width = display_width("Session ID").max(widest(&cells, |cell| &cell.session_id));
    let fixed_cols = date_width + provider_width + session_width + COL_GAP_COLS * 4;
    let remaining = TABLE_TARGET_COLS.saturating_sub(fixed_cols);
    let title_width = TITLE_MIN_COLS.max(remaining * 35 / 100);
    let cwd_width = CWD_MIN_COLS.max(remaining * 65 / 100);

    let mut lines = vec![format!(
        "{} | {} | {} | {} | Session ID",
        pad_to_width("Date", date_width),
        pad_to_width("Provider", provider_width),
        pad_to_width("Title", title_width),
        pad_to_width("Working dir", cwd_width),
    )];
    for cell in &cells {
        lines.push(format!(
            "{} | {} | {} | {} | {}",
            pad_to_width(&cell.date, date_width),
            pad_to_width(&cell.provider, provider_width),
            pad_to_width(
                &truncate_tail_ellipsis(&cell.title, title_width),
                title_width
            ),
            pad_to_width(
                &collapse_middle(&cell.working_directory, cwd_width),
                cwd_width
            ),
            cell.session_id,
        ));
    }
    lines.join("\n")
}

/// Maximum display width of each cell.
fn widest(cells: &[PreparedResumeRow], key: impl Fn(&PreparedResumeRow) -> &str) -> usize {
    cells.iter().map(key).map(display_width).max().unwrap_or(0)
}

/// Sanitizes cells and unifies missing values: control characters become spaces, blank (including empty) renders `—`.
fn prepare_resume_row(row: &SessionResumeTableRow) -> PreparedResumeRow {
    PreparedResumeRow {
        date: cell_text(&row.date_ymd),
        provider: cell_text(&row.provider),
        title: row
            .title
            .as_deref()
            .map(cell_text)
            .unwrap_or_else(|| MISSING.into()),
        working_directory: row
            .working_directory
            .as_deref()
            .map(cell_text)
            .unwrap_or_else(|| MISSING.into()),
        session_id: cell_text(&row.session_id),
    }
}

/// Cell text: control characters are sanitized to spaces; blank counts as missing and renders `—`.
fn cell_text(raw: &str) -> String {
    let text = sanitize(raw);
    if text.trim().is_empty() {
        MISSING.into()
    } else {
        text
    }
}

/// Right-pads with spaces to `width` columns by display width; returned as-is when already wider (no truncation).
fn pad_to_width(text: &str, width: usize) -> String {
    let used = display_width(text);
    if used >= width {
        text.to_string()
    } else {
        format!("{text}{}", " ".repeat(width - used))
    }
}

/// Tail ellipsis: when over `max_width`, take a prefix by display width and append `…` (1 column).
fn truncate_tail_ellipsis(text: &str, max_width: usize) -> String {
    let text = sanitize(text);
    if display_width(&text) <= max_width {
        return text;
    }
    let prefix = take_display_prefix(&text, max_width.saturating_sub(1));
    format!("{prefix}…")
}

/// Middle fold of a working directory: keep the first and last segments with `…` between (for example `C:/…/agent-session-grep`);
/// a single-segment path or a tiny budget falls back to a character-level middle fold.
fn collapse_middle(text: &str, max_width: usize) -> String {
    let text = sanitize(text);
    if display_width(&text) <= max_width {
        return text;
    }
    let parts: Vec<&str> = text.split(&['/', '\\'][..]).collect();
    if parts.len() <= 1 || max_width <= 3 {
        return char_fold_middle(&text, max_width);
    }
    let head_budget = (max_width - 3) / 2;
    let tail_budget = max_width - 3 - head_budget;
    let mut head: Vec<&str> = Vec::new();
    let mut head_used = 0usize;
    for (index, part) in parts.iter().enumerate() {
        let cost = display_width(part) + usize::from(index > 0);
        if index > 0 && head_used + cost > head_budget {
            break;
        }
        head_used += cost;
        head.push(part);
    }
    let mut tail: Vec<&str> = Vec::new();
    let mut tail_used = 0usize;
    for (offset, part) in parts.iter().rev().enumerate() {
        let cost = display_width(part) + 1;
        if offset > 0 && tail_used + cost > tail_budget {
            break;
        }
        tail_used += cost;
        tail.push(part);
    }
    let mut tail: Vec<&str> = tail.into_iter().rev().collect();
    if head.len() + tail.len() > parts.len() {
        tail.truncate(parts.len() - head.len());
    }
    let sep = text
        .chars()
        .find(|c| matches!(c, '/' | '\\'))
        .unwrap_or('/');
    let head_text = head.join(&sep.to_string());
    if tail.is_empty() {
        return format!("{head_text}{sep}…");
    }
    let tail_text = tail.join(&sep.to_string());
    format!("{head_text}{sep}…{sep}{tail_text}")
}

/// Character-level middle fold: prefix + `…` + suffix (fallback for a single-segment path or a tiny budget).
fn char_fold_middle(text: &str, max_width: usize) -> String {
    let prefix_width = max_width.saturating_sub(1) / 2;
    let suffix_width = max_width.saturating_sub(1) - prefix_width;
    let prefix = take_display_prefix(text, prefix_width);
    let suffix = take_display_suffix(text, suffix_width);
    format!("{prefix}…{suffix}")
}

/// Take a prefix by display width, char-boundary safe.
fn take_display_prefix(text: &str, max_width: usize) -> String {
    let mut prefix = String::new();
    let mut used = 0usize;
    for c in text.chars() {
        let width = char_display_width(c);
        if used + width > max_width {
            break;
        }
        used += width;
        prefix.push(c);
    }
    prefix
}

/// Take a suffix by display width (accumulated from the tail, then restored to the original order).
fn take_display_suffix(text: &str, max_width: usize) -> String {
    let mut suffix: Vec<char> = Vec::new();
    let mut used = 0usize;
    for c in text.chars().rev() {
        let width = char_display_width(c);
        if used + width > max_width {
            break;
        }
        used += width;
        suffix.push(c);
    }
    suffix.into_iter().rev().collect()
}

/// Display width of a string: wide characters (CJK, emoji, etc.) count 2 columns, zero-width characters 0.
fn display_width(text: &str) -> usize {
    text.chars().map(char_display_width).sum()
}

/// Zero-width characters: they take no terminal column but are still a `char`. Counting them as 1 column makes
/// emoji with a variation selector (`⚠\u{FE0F}`) or Latin with combining accents too wide and likewise skews the table.
fn is_zero_width(code: u32) -> bool {
    (0x0300..=0x036F).contains(&code) // combining diacritical marks
        || (0x200B..=0x200F).contains(&code) // zero-width space/joiners/direction marks
        || (0xFE00..=0xFE0F).contains(&code) // variation selectors (emoji presentation)
        || code == 0xFEFF // BOM / zero-width no-break space
        || (0xE0100..=0xE01EF).contains(&code) // variation selectors supplement
}

/// Emoji and other symbols rendered at 2 columns (the non-CJK part of UAX #11 East_Asian_Width=W).
///
/// The emoji ✅ ❌ 🚀 🎉 ⭐ are very common in AI coding-session text; counting them as 1 column shifts rows
/// containing emoji in the five-column `search` session table to the right, so users see misalignment, not a table.
fn is_wide_symbol(code: u32) -> bool {
    matches!(code,
        0x231A..=0x231B      // ⌚⌛
        | 0x2329..=0x232A    // 〈〉
        | 0x23E9..=0x23EC | 0x23F0 | 0x23F3
        | 0x25FD..=0x25FE
        | 0x2614..=0x2615
        | 0x2648..=0x2653
        | 0x267F | 0x2693 | 0x26A1
        | 0x26AA..=0x26AB
        | 0x26BD..=0x26BE
        | 0x26C4..=0x26C5
        | 0x26CE | 0x26D4 | 0x26EA
        | 0x26F2..=0x26F3
        | 0x26F5 | 0x26FA | 0x26FD
        | 0x2705
        | 0x270A..=0x270B
        | 0x2728 | 0x274C | 0x274E
        | 0x2753..=0x2755
        | 0x2757
        | 0x2795..=0x2797
        | 0x27B0 | 0x27BF
        | 0x2B1B..=0x2B1C
        | 0x2B50 | 0x2B55
        | 0x1F000..=0x1FAFF  // mahjong/cards/emoji blocks
    )
}

/// Display width of one character: wide 2 columns, zero-width 0 columns, everything else 1.
fn char_display_width(c: char) -> usize {
    let code = c as u32;
    if is_zero_width(code) {
        return 0;
    }
    if (0x1100..=0x115F).contains(&code) // Hangul Jamo
        || (0x2E80..=0x303E).contains(&code) // CJK radicals and punctuation
        || (0x3041..=0x33FF).contains(&code) // Kana, CJK compatibility
        || (0x3400..=0x4DBF).contains(&code) // CJK Extension A
        || (0x4E00..=0x9FFF).contains(&code) // CJK Unified Ideographs
        || (0xA000..=0xA4CF).contains(&code) // Yi
        || (0xA960..=0xA97F).contains(&code) // Hangul Jamo Extended-A
        || (0xAC00..=0xD7A3).contains(&code) // Hangul Syllables
        || (0xF900..=0xFAFF).contains(&code) // CJK Compatibility Ideographs
        || (0xFE10..=0xFE19).contains(&code) // Vertical Forms
        || (0xFE30..=0xFE4F).contains(&code) // CJK Compatibility Forms
        || (0xFF00..=0xFF60).contains(&code) // Fullwidth Forms
        || (0xFFE0..=0xFFE6).contains(&code) // Fullwidth Signs
        || (0x20000..=0x3FFFD).contains(&code) // CJK Extension B and later
        || is_wide_symbol(code)
    {
        2
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn page_more(token: &str) -> Page {
        Page {
            next_cursor: Some(token.into()),
            has_more: true,
        }
    }

    #[test]
    fn providers_renders_maturity_target_and_all_capabilities() {
        let data = json!({
            "providers": [{
                "provider_id": "claude-code",
                "variant_id": "claude-code/jsonl-v1",
                "maturity": "experimental",
                "maturity_target": "certified",
                "discover": "native",
                "probe": "native",
                "parse": "native",
                "search": "native",
                "context": "native",
                "resume": "derived",
                "handoff": "unsupported",
                "tool_activity": "partial",
                "source_span": "native",
                "incremental": "native"
            }, {
                "provider_id": "zcode",
                "variant_id": "",
                "maturity": "unsupported",
                "maturity_target": null,
                "discover": "unknown",
                "probe": "unknown",
                "parse": "unknown",
                "search": "unknown",
                "context": "unknown",
                "resume": "unknown",
                "handoff": "unknown",
                "tool_activity": "unknown",
                "source_span": "unknown",
                "incremental": "unknown"
            }]
        });
        let lines = render_success("providers", Outcome::Success, &data, &Page::default());
        assert_eq!(lines.len(), 5);
        assert_eq!(lines[0], "providers: 2");
        assert!(lines[1].contains("maturity=experimental"), "{lines:?}");
        assert!(lines[1].contains("target=certified"), "{lines:?}");
        assert!(lines[2].contains("tool_activity=partial"), "{lines:?}");
        assert!(lines[3].contains("target=—"), "{lines:?}");
        assert!(lines[3].contains("variant=—"), "{lines:?}");
        assert!(lines[4].contains("incremental=unknown"), "{lines:?}");
    }

    #[test]
    fn resume_renders_dry_run_preview() {
        let data = json!({
            "session_id": "ses_v1_aaa",
            "provider_id": "claude-code",
            "available": true,
            "command": "(cd /home/u/proj && claude --resume abc-123)",
            "working_directory": "/home/u/proj",
            "permission_mode": null,
            "permission_mode_verified": false,
            "unavailable_reason": null,
            "executed": false,
        });
        let lines = render_success("resume", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "session ses_v1_aaa  (provider claude-code)",
                "Command: (cd /home/u/proj && claude --resume abc-123)",
                "Working directory: /home/u/proj",
                "Permission mode: unverified (none by default; yolo/full-auto is never added automatically)",
                "dry-run: nothing was run. Add --yes to actually resume.",
            ]
        );
    }

    #[test]
    fn resume_renders_first_run_forced_preview() {
        let data = json!({
            "session_id": "ses_v1_ddd",
            "provider_id": "codex",
            "available": true,
            "command": "codex resume xyz",
            "working_directory": null,
            "permission_mode": null,
            "permission_mode_verified": false,
            "unavailable_reason": null,
            "executed": false,
            "first_run_preview": true,
        });
        let lines = render_success("resume", Outcome::Success, &data, &Page::default());
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("First use: preview was forced and nothing was run")),
            "{lines:?}"
        );
        assert!(
            lines.iter().any(|l| l.contains("--yes was ignored")),
            "{lines:?}"
        );
    }

    #[test]
    fn resume_renders_unavailable_without_command_line() {
        let data = json!({
            "session_id": "ses_v1_bbb",
            "provider_id": null,
            "available": false,
            "command": null,
            "working_directory": null,
            "permission_mode": null,
            "unavailable_reason": "no resume metadata claims",
            "executed": false,
        });
        let lines = render_success("resume", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "session ses_v1_bbb  (provider —)",
                "Cannot resume: no resume metadata claims",
                "Note: the history is still searchable; it just cannot be resumed in place.",
            ]
        );
    }

    #[test]
    fn resume_renders_executed_state() {
        let data = json!({
            "session_id": "ses_v1_ccc",
            "provider_id": "codex",
            "available": true,
            "command": "codex resume xyz",
            "working_directory": null,
            "permission_mode": "--dangerously-bypass-approvals-and-sandbox",
            "unavailable_reason": null,
            "executed": true,
        });
        let lines = render_success("resume", Outcome::Success, &data, &Page::default());
        assert!(
            lines
                .iter()
                .any(|l| l == "Executed: the provider process was started and has exited.")
        );
        assert!(
            lines
                .iter()
                .any(|l| l == "Permission mode: --dangerously-bypass-approvals-and-sandbox")
        );
    }

    #[test]
    fn handoff_renders_sections_and_schema() {
        let data = json!({
            "pack_id": "pack_v1_abcd1234",
            "schema_version": "1.0",
            "catalog_generation": 3,
            "created_at": "2026-08-16T01:00:00Z",
            "confidence": { "overall": "high" },
            "matched_sessions": [
                { "session_id": "ses_v1_aaa", "occurrences": 2 }
            ],
            "evidence": [
                { "message_id": "msg_v1_aaa", "text": "the real evidence text" }
            ],
            "inference": [],
            "truncation": { "truncated": false, "reason": "none", "dropped_count": 0 },
        });
        let lines = render_success("handoff", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "handoff pack pack_v1_abcd1234 (schema 1.0; generation 3)",
                "created_at: 2026-08-16T01:00:00Z",
                "confidence: high",
                "matched_sessions: 1",
                "  ses_v1_aaa  (2 occurrence(s))",
                "evidence: 1",
                "  [msg_v1_aaa] the real evidence text",
                "inference: none (deterministic)",
            ]
        );
    }

    #[test]
    fn handoff_renders_truncation_when_incomplete() {
        let data = json!({
            "pack_id": "pack_v1_x",
            "schema_version": "1.0",
            "catalog_generation": 1,
            "created_at": "2026-08-16T01:00:00Z",
            "confidence": { "overall": "low" },
            "matched_sessions": [],
            "evidence": [],
            "inference": [],
            "truncation": { "truncated": true, "reason": "max_evidence", "dropped_count": 9 },
        });
        let lines = render_success("handoff", Outcome::Success, &data, &Page::default());
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("matched_sessions: none"))
        );
        assert!(
            lines
                .iter()
                .any(|l| l == "truncated: reason=max_evidence dropped=9")
        );
    }

    #[test]
    fn search_renders_ranked_hits_with_generation_header() {
        let data = json!({
            "hits": [
                { "id": "msg_v1_aaaa", "score": 1.234 },
                { "id": "msg_v1_bbbb", "score": 0.5 },
            ],
            "generation": 7,
            "truncation": { "truncated": false, "reason": null },
        });
        let lines = render_success("search", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "2 hit(s) (generation 7)",
                "  1. msg_v1_aaaa  score 1.23",
                "  2. msg_v1_bbbb  score 0.50",
            ]
        );
    }

    #[test]
    fn search_zero_hits_is_worded() {
        let data = json!({
            "hits": [],
            "generation": 1,
            "truncation": { "truncated": false, "reason": null },
        });
        let lines = render_success("search", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "no hits",
                "Tip: try shorter or fewer keywords (for example a single word).",
            ]
        );
    }

    #[test]
    fn search_appends_truncation_and_cursor_hint() {
        let data = json!({
            "hits": [{ "id": "msg_v1_aaaa", "score": 2.0 }],
            "generation": 3,
            "truncation": { "truncated": true, "reason": "max_items" },
        });
        let lines = render_success("search", Outcome::Partial, &data, &page_more("tok.abc"));
        assert_eq!(
            lines,
            [
                "1 hit(s) (generation 3)",
                "  1. msg_v1_aaaa  score 2.00",
                "truncated: max_items",
                "More results: copy the line below to add --cursor and fetch the next page (the cursor is valid for about 15 minutes)",
                "  --cursor tok.abc",
            ]
        );
    }

    #[test]
    fn search_renders_hit_text_preview_when_present() {
        // The CLI attaches a text field before human rendering: a hit carrying a text preview shows a snippet line.
        let data = json!({
            "hits": [{ "id": "msg_v1_aaaa", "score": 2.0, "text": "这是一条关于配置的正文" }],
            "generation": 3,
            "truncation": { "truncated": false, "reason": null },
        });
        let lines = render_success("search", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "1 hit(s) (generation 3)",
                "  1. msg_v1_aaaa  score 2.00",
                "     这是一条关于配置的正文",
            ]
        );
    }

    #[test]
    fn search_renders_snippet_field_when_present() {
        // Legacy field name compatibility: the renderer accepts both snippet and text (since ADR-0008 the
        // snippet is carried by text and snippet is read as a fallback).
        let data = json!({
            "hits": [{ "id": "msg_v1_aaaa", "score": 2.0, "snippet": "新的 snippet 字段" }],
            "generation": 3,
            "truncation": { "truncated": false, "reason": null },
        });
        let lines = render_success("search", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "1 hit(s) (generation 3)",
                "  1. msg_v1_aaaa  score 2.00",
                "     新的 snippet 字段",
            ]
        );
    }

    #[test]
    fn search_hit_without_preview_omits_snippet_line() {
        let data = json!({
            "hits": [{ "id": "msg_v1_aaaa", "score": 2.0 }],
            "generation": 3,
            "truncation": { "truncated": false, "reason": null },
        });
        let lines = render_success("search", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            ["1 hit(s) (generation 3)", "  1. msg_v1_aaaa  score 2.00",]
        );
    }

    /// Renders one hit carrying `text` and returns the snippet preview line (the tests fix that the preview line is the last line).
    fn rendered_preview_line(text: &str, why_matched: Option<Value>) -> String {
        let mut hit = json!({ "id": "msg_v1_aaaa", "score": 2.0, "text": text });
        if let Some(terms) = why_matched {
            hit["why_matched"] = terms;
        }
        let data = json!({
            "hits": [hit],
            "generation": 3,
            "truncation": { "truncated": false, "reason": null },
        });
        let lines = render_success("search", Outcome::Success, &data, &Page::default());
        lines.last().expect("preview line").clone()
    }

    #[test]
    fn search_preview_recenters_on_late_literal_term() {
        // The application text window defaults to 2000 characters with the anchor near 1/3; a human preview of
        // at most 120 characters must move onto the hit (case-insensitive), otherwise a long-window hit is invisible in the CLI.
        let text = format!("{} NEEDLE {}", "x".repeat(300), "y".repeat(300));
        let line = rendered_preview_line(&text, Some(json!(["needle"])));
        assert_eq!(
            line,
            format!("     {} NEEDLE {}", "x".repeat(39), "y".repeat(73))
        );
    }

    #[test]
    fn search_preview_keeps_term_at_text_start() {
        // The hit is at the very start of the text: no context to the left, so the preview equals the existing prefix.
        let text = format!("needle {}", "x".repeat(300));
        let line = rendered_preview_line(&text, Some(json!(["needle"])));
        assert_eq!(line, format!("     needle {}", "x".repeat(113)));
    }

    #[test]
    fn search_preview_keeps_term_at_text_end() {
        // The hit is at the end of the text: no context to the right, so the preview closes at the tail.
        let text = format!("{}needle", "x".repeat(300));
        let line = rendered_preview_line(&text, Some(json!(["needle"])));
        assert_eq!(line, format!("     {}needle", "x".repeat(40)));
    }

    #[test]
    fn search_preview_falls_back_to_prefix_without_terms() {
        // No why_matched or no term hit -> the existing prefix behaviour is unchanged.
        let text = format!("{}needle", "x".repeat(300));
        let prefix = format!("     {}", "x".repeat(120));
        assert_eq!(rendered_preview_line(&text, None), prefix);
        assert_eq!(
            rendered_preview_line(&text, Some(json!(["absent"]))),
            prefix
        );
    }

    #[test]
    fn search_preview_sanitizes_control_characters_around_the_term() {
        // After the window moves onto the hit, control characters still follow preview's single-line rule (replaced by spaces).
        let text = format!("{}\tneedle\n{}", "x".repeat(300), "y".repeat(300));
        let line = rendered_preview_line(&text, Some(json!(["needle"])));
        assert_eq!(
            line,
            format!("     {} needle {}", "x".repeat(39), "y".repeat(73))
        );
        assert!(!line.chars().any(char::is_control), "{line:?}");
    }

    #[test]
    fn search_preview_keeps_short_text_unchanged() {
        // The text does not exceed the preview limit: output whole, no shifting.
        let line = rendered_preview_line("short needle text", Some(json!(["needle"])));
        assert_eq!(line, "     short needle text");
    }

    #[test]
    fn search_preview_prefers_earliest_position_over_term_order() {
        // The anchor is decided by position in the text: the earlier hit wins, independent of why_matched order.
        let text = format!("{}first{}second", "x".repeat(300), "y".repeat(300));
        let line = rendered_preview_line(&text, Some(json!(["second", "first"])));
        assert!(line.contains("first"), "{line}");
        assert!(!line.contains("second"), "{line}");
    }

    #[test]
    fn search_preview_maps_expansion_offsets_to_original_characters() {
        // The lowercase expansion of İ is i + U+0307: slicing by an expanded offset would split the original
        // character, so the preview must map back to original character boundaries (same rule as the application hit window).
        let text = format!("{}İSTANBUL tail", "x".repeat(300));
        let line = rendered_preview_line(&text, Some(json!(["i\u{307}stan"])));
        assert!(line.contains("İSTAN"), "{line}");
        assert!(text.contains(line.trim_start()), "{line:?}");
    }

    #[test]
    fn cursor_hint_requires_both_has_more_and_token() {
        let data = json!({
            "hits": [],
            "generation": 1,
            "truncation": { "truncated": false, "reason": null },
        });
        // has_more but no token: better no continuation line than an unusable hint.
        let page = Page {
            next_cursor: None,
            has_more: true,
        };
        assert_eq!(
            render_success("search", Outcome::Success, &data, &page),
            [
                "no hits",
                "Tip: try shorter or fewer keywords (for example a single word).",
            ]
        );
        // A token but has_more=false: likewise no continuation line.
        let page = Page {
            next_cursor: Some("tok".into()),
            has_more: false,
        };
        assert_eq!(
            render_success("search", Outcome::Success, &data, &page),
            [
                "no hits",
                "Tip: try shorter or fewer keywords (for example a single word).",
            ]
        );
    }

    #[test]
    fn partial_outcome_without_truncation_metadata_degrades_to_placeholder() {
        let lines = render_success(
            "search",
            Outcome::Partial,
            &json!({ "hits": [] }),
            &Page::default(),
        );
        assert_eq!(
            lines,
            [
                "no hits",
                "Tip: try shorter or fewer keywords (for example a single word).",
                "truncated: ?"
            ]
        );
    }

    #[test]
    fn list_renders_id_and_sanitized_payload_preview() {
        let long_payload = format!("a\tb\nc{}", "d".repeat(100));
        let data = json!({
            "entries": [
                { "id": "msg_v1_aaaa", "payload": long_payload },
                { "id": "ses_v1_bbbb", "payload": "{\"document\":\"doc_v1_x\"}" },
            ],
            "generation": 4,
            "truncation": { "truncated": false, "reason": null },
        });
        let lines = render_success("list", Outcome::Success, &data, &Page::default());
        // Control characters become spaces, then truncated at 60 characters: "a b c" is 5 characters + 55 d.
        let expected_preview = format!("a b c{}", "d".repeat(55));
        assert_eq!(expected_preview.chars().count(), LIST_PREVIEW_CHARS);
        assert_eq!(
            lines,
            [
                "2 entries (generation 4)".to_string(),
                format!("  msg_v1_aaaa  {expected_preview}"),
                "  ses_v1_bbbb  {\"document\":\"doc_v1_x\"}".to_string(),
            ]
        );
    }

    #[test]
    fn list_zero_entries_is_worded() {
        let data = json!({
            "entries": [],
            "generation": 0,
            "truncation": { "truncated": false, "reason": null },
        });
        let lines = render_success("list", Outcome::Success, &data, &Page::default());
        assert_eq!(lines, ["catalog is empty"]);
    }

    #[test]
    fn list_renders_title_instead_of_payload_preview_when_present() {
        // Derived title (#6): session entries with a title key show the title; without one the
        // payload preview line is kept (byte-compatible with the existing output).
        let data = json!({
            "entries": [
                {
                    "id": "ses_v1_bbbb",
                    "payload": "{\"document\":\"doc_v1_x\"}",
                    "title": "修复数据库连接超时",
                },
                { "id": "ses_v1_cccc", "payload": "{\"document\":\"doc_v1_y\"}" },
            ],
            "generation": 4,
            "truncation": { "truncated": false, "reason": null },
        });
        let lines = render_success("list", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "2 entries (generation 4)".to_string(),
                "  ses_v1_bbbb  修复数据库连接超时".to_string(),
                "  ses_v1_cccc  {\"document\":\"doc_v1_y\"}".to_string(),
            ]
        );
    }

    #[test]
    fn get_returns_payload_lines_verbatim_without_trailing_blanks() {
        let data = json!({ "payload": "alpha\nbeta\n\n" });
        let lines = render_success("get", Outcome::Success, &data, &Page::default());
        assert_eq!(lines, ["alpha", "beta"]);
    }

    #[test]
    fn get_null_payload_is_not_found() {
        let data = json!({ "payload": null });
        let lines = render_success("get", Outcome::Success, &data, &Page::default());
        assert_eq!(lines, ["not found"]);
    }

    #[test]
    fn show_renders_curated_fields_only() {
        // human mode shows only role/text/timestamp/session; internal fields are left to json mode.
        let data = json!({
            "entity": {
                "text": "hello",
                "role": "user",
                "span": { "start": 10 },
                "is_sidechain": false,
                "timestamp": "2026-07-28T00:00:00Z",
                "session": "ses_v1_abc",
                "parent": null,
                "spans": [],
            }
        });
        let lines = render_success("show", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "role: user",
                "timestamp: 2026-07-28T00:00:00Z",
                "session: ses_v1_abc",
                "text: hello",
                "Use context <session> to expand the full context of this session.",
            ]
        );
    }

    #[test]
    fn show_null_entity_is_not_found() {
        let data = json!({ "entity": null });
        let lines = render_success("show", Outcome::Success, &data, &Page::default());
        assert_eq!(lines, ["not found"]);
    }

    #[test]
    fn show_session_entity_falls_back_to_generic_kv() {
        // A session container has no role/text: no message projection, expand by top-level fields; no `?`,
        // no invented context hint.
        let data = json!({
            "entity": {
                "document": "doc_v1_x",
                "documents": ["doc_v1_x"],
                "messages": ["msg_v1_a", "msg_v1_b"],
            }
        });
        let lines = render_success("show", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "document: doc_v1_x",
                "documents: [\"doc_v1_x\"]",
                "messages: [\"msg_v1_a\",\"msg_v1_b\"]",
            ]
        );
    }

    #[test]
    fn show_document_entity_falls_back_to_generic_kv() {
        let data = json!({
            "entity": {
                "provider": "claude-code",
                "variant": "claude-code/jsonl-v1",
                "fingerprint": "0123abcd",
                "len": 128,
            }
        });
        let lines = render_success("show", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "fingerprint: 0123abcd",
                "len: 128",
                "provider: claude-code",
                "variant: claude-code/jsonl-v1",
            ]
        );
    }

    #[test]
    fn show_message_without_session_omits_fabricated_hint() {
        // With an unknown session reference the `context <session>` hint cannot be run: keep the four-line
        // projection and do not render the hint line.
        let data = json!({
            "entity": {
                "role": "user",
                "text": "hello",
                "timestamp": "2026-07-28T00:00:00Z",
            }
        });
        let lines = render_success("show", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "role: user",
                "timestamp: 2026-07-28T00:00:00Z",
                "session: ?",
                "text: hello",
            ]
        );
    }

    #[test]
    fn show_legacy_bare_text_payload_gets_curated_projection() {
        // The main.rs fallback shape {role: null, text: <bytes>} for non-JSON payloads:
        // still a message entity, takes the curated projection rather than kv.
        let data = json!({ "entity": { "role": null, "text": "raw bytes" } });
        let lines = render_success("show", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            ["role: ?", "timestamp: ?", "session: ?", "text: raw bytes",]
        );
    }

    #[test]
    fn context_renders_header_numbered_messages_and_evidence() {
        let data = json!({
            "session_id": "ses_v1_abc",
            "session": { "document": "doc_v1_x", "messages": ["msg_v1_a", "msg_v1_b"] },
            "branch_leaf": "msg_v1_b",
            "messages": [
                {
                    "id": "msg_v1_a",
                    "message_id": "msg_v1_a",
                    "payload": { "role": "user", "text": "hello\nworld", "is_sidechain": false },
                },
                {
                    "id": "msg_v1_b",
                    "message_id": "msg_v1_b",
                    "payload": { "role": "assistant", "text": "t".repeat(100) },
                },
                { "id": "msg_v1_c", "message_id": "msg_v1_c", "payload": { "role": null } },
            ],
            "evidence": [
                { "occurrence_id": "aa", "message_id": "msg_v1_a", "generation": 9 },
                { "occurrence_id": "bb", "message_id": "msg_v1_b", "generation": 9 },
            ],
            "truncation": { "truncated": true, "reason": "max_messages" },
            "generation": 9,
        });
        let lines = render_success("context", Outcome::Partial, &data, &Page::default());
        // The 100 t characters of msg_v1_b exceed CONTEXT_TEXT_CHARS: truncated and labelled with the real wire id.
        let truncated_text = format!(
            "{}…(truncated; use show msg_v1_b for the full text)",
            "t".repeat(CONTEXT_TEXT_CHARS)
        );
        assert_eq!(
            lines,
            [
                "session ses_v1_abc  branch leaf msg_v1_b  (generation 9)".to_string(),
                "  1. [user] hello world".to_string(),
                format!("  2. [assistant] {truncated_text}"),
                "  3. [?] ?".to_string(),
                "evidence: 2 span(s)".to_string(),
                "truncated: max_messages".to_string(),
            ]
        );
    }

    #[test]
    fn context_truncation_hint_falls_back_to_id_when_message_id_missing() {
        let data = json!({
            "session_id": "ses_v1_abc",
            "messages": [
                { "id": "msg_v1_only_id", "payload": { "role": "user", "text": "t".repeat(100) } },
            ],
            "evidence": [],
            "truncation": { "truncated": false, "reason": null },
            "generation": 1,
        });
        let lines = render_success("context", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines[1],
            format!(
                "  1. [user] {}…(truncated; use show msg_v1_only_id for the full text)",
                "t".repeat(CONTEXT_TEXT_CHARS)
            )
        );
    }

    #[test]
    fn context_truncation_without_any_id_omits_show_hint() {
        let data = json!({
            "session_id": "ses_v1_abc",
            "messages": [
                { "payload": { "role": "user", "text": "t".repeat(100) } },
            ],
            "evidence": [],
            "truncation": { "truncated": false, "reason": null },
            "generation": 1,
        });
        let lines = render_success("context", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines[1],
            format!("  1. [user] {}…(truncated)", "t".repeat(CONTEXT_TEXT_CHARS))
        );
    }

    #[test]
    fn context_zero_messages_keeps_worded_header_and_evidence() {
        let data = json!({
            "session_id": "ses_v1_abc",
            "session": { "document": "doc_v1_x", "messages": [] },
            "branch_leaf": null,
            "messages": [],
            "evidence": [],
            "truncation": { "truncated": false, "reason": null },
            "generation": 2,
        });
        let lines = render_success("context", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "session ses_v1_abc  branch leaf none  (generation 2)",
                "evidence: 0 span(s)",
            ]
        );
    }

    #[test]
    fn status_renders_entities_and_generation() {
        let data = json!({ "catalog_count": 5, "generation": 2 });
        let lines = render_success("status", Outcome::Success, &data, &Page::default());
        assert_eq!(lines, ["entities: 5", "generation: 2"]);
    }

    #[test]
    fn status_renders_usage_line_when_projection_present() {
        // When the usage projection exists with facts a summary line is appended; sessions==0 means "no facts"
        // (unknown), not "zero usage" - the two wordings must stay distinct.
        let data = json!({
            "catalog_count": 5,
            "generation": 2,
            "usage": {
                "sessions": 2,
                "input_tokens": 108,
                "output_tokens": 53,
                "cache_read_tokens": 32,
                "cache_write_tokens": 20,
                "reasoning_tokens": 1,
                "observed_events": 1,
                "derived_events": 1,
            },
        });
        let lines = render_success("status", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "entities: 5",
                "generation: 2",
                "usage: 2 session(s) input 108 output 53 cache_read 32 (derived 1 event(s))",
            ]
        );

        let empty = json!({
            "catalog_count": 5,
            "generation": 2,
            "usage": {
                "sessions": 0,
                "input_tokens": 0,
                "output_tokens": 0,
                "cache_read_tokens": 0,
                "cache_write_tokens": 0,
                "reasoning_tokens": 0,
                "observed_events": 0,
                "derived_events": 0,
            },
        });
        let lines = render_success("status", Outcome::Success, &empty, &Page::default());
        assert_eq!(
            lines,
            [
                "entities: 5",
                "generation: 2",
                "usage: no provider usage records (0 sessions carry usage facts)",
            ]
        );
    }

    #[test]
    fn status_missing_fields_degrade_to_placeholders() {
        let lines = render_success("status", Outcome::Success, &json!({}), &Page::default());
        assert_eq!(lines, ["entities: ?", "generation: ?"]);
    }

    #[test]
    fn status_renders_repo_aggregation_lines() {
        // With repo facts: one line per repository (slug + session count), in the same order as the backend aggregate.
        let data = json!({
            "catalog_count": 5,
            "generation": 2,
            "repos": [
                {"repo_slug": "github.com/o/shared", "sessions": 2},
                {"repo_slug": "github.com/o/solo", "sessions": 1},
            ],
        });
        let lines = render_success("status", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "entities: 5",
                "generation: 2",
                "repos: 2 repo(s)",
                "  github.com/o/shared  2 session(s)",
                "  github.com/o/solo  1 session(s)",
            ]
        );
        // Empty list = no repo identity recorded (unknown != zero).
        let empty = json!({ "catalog_count": 5, "generation": 2, "repos": [] });
        let lines = render_success("status", Outcome::Success, &empty, &Page::default());
        assert_eq!(
            lines,
            [
                "entities: 5",
                "generation: 2",
                "repos: no repository identity records (0 sessions derived a repo slug)",
            ]
        );
    }

    #[test]
    fn unknown_command_falls_back_to_sorted_key_value_lines() {
        let data = json!({
            "variant": "claude-code/v1",
            "committed": 3,
            "unchanged": 0,
            "skipped": 0,
            "generation": 4,
            "source_fp": "b3:abcd",
        });
        let lines = render_success("frobnicate", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "committed: 3",
                "generation: 4",
                "skipped: 0",
                "source_fp: b3:abcd",
                "unchanged: 0",
                "variant: claude-code/v1",
            ]
        );
    }

    #[test]
    fn sync_renders_field_stats_with_unit_annotations() {
        let data = json!({
            "sources": 2,
            "messages": 10,
            "committed": 10,
            "emitted": 3,
            "unchanged": 7,
            "skipped": 0,
            "diagnostics": 0,
            "generation": 4,
        });
        let lines = render_success("sync", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "sources: 2 (source files scanned in this run)",
                "emitted: 3 (messages newly parsed in this run)",
                "unchanged: 7 (existing messages that did not change; a message count, not a file count)",
                "skipped: 0 (messages that could not be stored because of their format)",
                "generation: 4 (current ingest generation)",
                "Summary: 3 new message(s).",
            ]
        );
        let data = json!({
            "tool": "agent-session-grep",
            "version": "0.1.0",
            "db": "not-checked",
            "schema": null,
        });
        let lines = render_success("doctor", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "db: not-checked",
                "schema: null",
                "tool: agent-session-grep",
                "version: 0.1.0",
            ]
        );
    }

    #[test]
    fn ingest_renders_dedicated_single_source_fields() {
        // An ingest response has no `sources` field: the dedicated layout always reports 1 (single file) and renders
        // only the fields the response actually carries, with no `sources: ?`.
        let data = json!({
            "variant": "claude-code/jsonl-v1",
            "emitted": 3,
            "committed": 3,
            "unchanged": 0,
            "skipped": 0,
            "diagnostics": 1,
            "generation": 4,
            "source_fp": "b3:abcd",
        });
        let lines = render_success("ingest", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "sources: 1 (source files scanned in this run)",
                "variant: claude-code/jsonl-v1",
                "source_fp: b3:abcd",
                "committed: 3 (messages newly stored in this run)",
                "diagnostics: 1 (parse diagnostics)",
                "Summary: 3 new message(s).",
            ]
        );
    }

    #[test]
    fn ingest_unchanged_file_summarizes_no_new_messages() {
        // Re-ingesting an unchanged file: committed is 0 and the summary line honestly reports "no change".
        let data = json!({
            "variant": "claude-code/jsonl-v1",
            "emitted": 3,
            "committed": 0,
            "unchanged": 3,
            "skipped": 0,
            "diagnostics": 0,
            "generation": 4,
            "source_fp": "b3:abcd",
        });
        let lines = render_success("ingest", Outcome::Success, &data, &Page::default());
        assert_eq!(
            lines,
            [
                "sources: 1 (source files scanned in this run)",
                "variant: claude-code/jsonl-v1",
                "source_fp: b3:abcd",
                "committed: 0 (messages newly stored in this run)",
                "diagnostics: 0 (parse diagnostics)",
                "Summary: no new messages (the source files did not change).",
            ]
        );
    }

    #[test]
    fn ingest_missing_fields_render_nothing_not_question_marks() {
        let lines = render_success("ingest", Outcome::Success, &json!({}), &Page::default());
        assert_eq!(lines, ["sources: 1 (source files scanned in this run)"]);
    }

    #[test]
    fn non_object_data_never_panics_and_stays_single_line() {
        let odd_values = [
            json!(null),
            json!("x\r\ny"),
            json!(3),
            json!([1, 2]),
            json!({}),
        ];
        let commands = [
            "search", "list", "get", "show", "context", "status", "sync", "ingest", "wat",
        ];
        for command in commands {
            for data in &odd_values {
                for outcome in [Outcome::Success, Outcome::Partial] {
                    let lines = render_success(command, outcome, data, &page_more("tok"));
                    for line in &lines {
                        assert!(
                            !line.contains('\n') && !line.contains('\r'),
                            "control char leaked from {command}: {line:?}"
                        );
                    }
                    assert!(lines.last().is_none_or(|line| !line.trim().is_empty()));
                }
            }
        }
    }

    #[test]
    fn search_table_appends_wire_id_next_step_commands() {
        // 2026-08-29 audit: human search printed only the five-column table, whose Session ID is the provider
        // native id and `context <it>` exits 2; the search -> show <msg_id> -> context <ses_id>
        // promised by `--help` therefore broke at the first step.
        // Copy-pasteable wire-id commands must follow the table.
        let data = json!({
            "generation": 3,
            "hits": [{
                "id": "msg_v1_m1",
                "session_id": "ses_v1_s1",
                "score": 1.0,
                "text": "hit body",
            }],
            "session_resume_rows": [{
                "date": "2026-08-14",
                "provider": "claude-code",
                "title": "hit body",
                "working_directory": "C:/dev/x",
                // provider-native id: no wire-id command accepts it
                "session_id": "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
            }],
        });
        let lines = render_success("search", Outcome::Success, &data, &Page::default());
        assert!(
            lines.iter().any(|line| line.contains("Title")),
            "the frozen five-column header must be kept: {lines:?}"
        );
        assert!(
            lines.iter().any(|line| line == "  context ses_v1_s1"),
            "missing copy-pasteable context wire-id command: {lines:?}"
        );
        assert!(
            lines.iter().any(|line| line == "  show msg_v1_m1"),
            "missing copy-pasteable show wire-id command: {lines:?}"
        );
    }

    #[test]
    fn search_table_without_hit_ids_fabricates_no_next_step() {
        // No wire id means no hint, and never an invented id.
        let data = json!({
            "generation": 3,
            "hits": [],
            "session_resume_rows": [{
                "date": "2026-08-14",
                "provider": "claude-code",
                "title": "t",
                "working_directory": "C:/dev/x",
                "session_id": "native-id",
            }],
        });
        let lines = render_success("search", Outcome::Success, &data, &Page::default());
        assert!(
            !lines.iter().any(|line| line.contains("Next steps")),
            "no next-step hint is allowed when there are no hits: {lines:?}"
        );
    }

    #[test]
    fn resume_table_renders_five_columns_in_contract_order() {
        let rows = [resume_row(
            "2026-08-14",
            "claude-code",
            Some("配置数据库连接"),
            Some("C:/dev/agent-session-grep"),
            "ses_v1_abc",
        )];
        let output = render_session_resume_table(&rows);
        // Column widths: date 10, Provider 11 (full content width), Session ID 10;
        // remaining 100 - 10 - 11 - 10 - 12 = 57 -> title 19, working dir 37.
        let header = format!(
            "Date{} | Provider{} | Title{} | Working dir{} | Session ID",
            " ".repeat(6),
            " ".repeat(3),
            " ".repeat(14),
            " ".repeat(26),
        );
        let body = format!(
            "2026-08-14 | claude-code | 配置数据库连接{} | C:/dev/agent-session-grep{} | ses_v1_abc",
            " ".repeat(5),
            " ".repeat(12),
        );
        assert_eq!(output, format!("{header}\n{body}"));
    }

    #[test]
    fn resume_table_never_truncates_provider_or_session_id() {
        let provider = "hyperbolic-parallel-provider-v9";
        let session_id = format!("ses_v1_{}", "abcdef0123456789".repeat(4));
        let rows = [resume_row(
            "2026-08-14",
            provider,
            Some("短标题"),
            Some("C:/a"),
            &session_id,
        )];
        let output = render_session_resume_table(&rows);
        let body = output.lines().nth(1).unwrap();
        // Session ID is the last column and unpadded: the whole line must end with the full ID.
        assert!(
            body.ends_with(&session_id),
            "session id truncated: {body:?}"
        );
        // Provider takes its full content width: it appears whole and right before the column separator.
        assert!(
            body.contains(&format!("{provider} |")),
            "provider truncated: {body:?}"
        );
    }

    #[test]
    fn resume_table_renders_dash_for_missing_values() {
        let rows = [
            resume_row("", "codex", None, None, "ses_v1_xyz"),
            resume_row("", "", None, None, "ses_v1_uvw"),
        ];
        let output = render_session_resume_table(&rows);
        // Column widths: date 10, Provider 8, Session ID 10; remaining 60 -> title 21, working dir 39.
        let row1 = format!(
            "—{} | codex{} | —{} | —{} | ses_v1_xyz",
            " ".repeat(9),
            " ".repeat(3),
            " ".repeat(20),
            " ".repeat(38),
        );
        let row2 = format!(
            "—{} | —{} | —{} | —{} | ses_v1_uvw",
            " ".repeat(9),
            " ".repeat(7),
            " ".repeat(20),
            " ".repeat(38),
        );
        assert_eq!(output.lines().nth(1), Some(row1.as_str()));
        assert_eq!(output.lines().nth(2), Some(row2.as_str()));
    }

    #[test]
    fn collapse_middle_keeps_head_and_tail_segments() {
        // 30-column budget: first segment C:/Users, last segment agent-session-grep, folded in the middle.
        assert_eq!(
            collapse_middle("C:/Users/someone/dev/agent-session-grep", 30),
            "C:/Users/…/agent-session-grep"
        );
        // Backslash paths fold the same way, the separator is kept as is.
        assert_eq!(
            collapse_middle(r"C:\Users\someone\dev\agent-session-grep", 30),
            r"C:\Users\…\agent-session-grep"
        );
        // Returned as-is when the width is enough.
        assert_eq!(
            collapse_middle("C:/dev/agent-session-grep", 40),
            "C:/dev/agent-session-grep"
        );
        // A single-segment path degrades to a character-level middle fold.
        assert_eq!(
            collapse_middle("abcdefghijklmnopqrstuvwxyz", 10),
            "abcd…vwxyz"
        );
    }

    #[test]
    fn display_width_counts_cjk_as_two_columns() {
        assert_eq!(display_width("会话标题"), 8);
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("2026-08-14"), 10);
        // 12-column budget: take a prefix by display width (10 columns) then add `…` (1 column).
        assert_eq!(
            truncate_tail_ellipsis("这是一段非常非常长的会话标题", 12),
            "这是一段非…"
        );
        // Not truncated when it does not exceed the width.
        assert_eq!(truncate_tail_ellipsis("short", 12), "short");
    }

    #[test]
    fn resume_table_truncates_cjk_title_by_display_width() {
        // Title column 19: 20 CJK characters (40 columns) -> keep 9 characters + `…` by display width.
        let rows = [resume_row(
            "2026-08-14",
            "claude-code",
            Some(&"标".repeat(20)),
            Some("C:/a"),
            "ses_v1_abc",
        )];
        let output = render_session_resume_table(&rows);
        let body = output.lines().nth(1).unwrap();
        let expected_title = format!("{}…", "标".repeat(9));
        assert!(
            body.contains(&format!("{expected_title} |")),
            "title not truncated by display width: {body:?}"
        );
    }

    #[test]
    fn display_width_counts_emoji_and_astral_cjk_as_two_columns() {
        // emoji take 2 columns in a terminal; counting them as 1 would skew the five-column search session table.
        assert_eq!(display_width("🚀"), 2);
        assert_eq!(display_width("✅❌"), 4);
        assert_eq!(display_width("⭐✨"), 4);
        // CJK Extension B (from U+20000) is also a wide character.
        assert_eq!(display_width("\u{20000}"), 2);
        // Variation selectors and combining marks are zero-width and take no extra column.
        assert_eq!(display_width("\u{26A0}\u{FE0F}"), 1);
        assert_eq!(display_width("e\u{0301}"), 1);
        // BMP Latin and the existing CJK behaviour are unchanged.
        assert_eq!(display_width("ok"), 2);
        assert_eq!(display_width("会话"), 4);
    }

    #[test]
    fn resume_table_keeps_columns_aligned_across_emoji_ascii_and_cjk_titles() {
        // The same column must land on the same display column under three kinds of title (emoji / ASCII / CJK);
        // regression for the 2026-08-29 audit: an emoji title used to shift the working directory and Session ID right.
        let rows = [
            resume_row(
                "2026-08-14",
                "claude-code",
                Some("wprobe 🚀🚀"),
                Some("C:/a"),
                "ses_v1_abc",
            ),
            resume_row(
                "2026-08-14",
                "claude-code",
                Some("wprobe AAAA"),
                Some("C:/a"),
                "ses_v1_abc",
            ),
            resume_row(
                "2026-08-14",
                "claude-code",
                Some("wprobe 中中"),
                Some("C:/a"),
                "ses_v1_abc",
            ),
        ];
        let output = render_session_resume_table(&rows);
        let widths: Vec<usize> = output.lines().map(display_width).collect();
        assert_eq!(
            widths
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            1,
            "all rows must have the same display width (column alignment): {widths:?}\n{output}"
        );
    }

    #[test]
    fn resume_table_truncates_emoji_title_by_display_width() {
        // Title column 19: 10 emoji (20 columns) -> only 9 fit (18 columns) + `…`.
        let rows = [resume_row(
            "2026-08-14",
            "claude-code",
            Some(&"🚀".repeat(10)),
            Some("C:/a"),
            "ses_v1_abc",
        )];
        let output = render_session_resume_table(&rows);
        let body = output.lines().nth(1).unwrap();
        assert!(
            body.contains(&format!("{}…", "🚀".repeat(9))),
            "emoji title not truncated by display width: {body:?}"
        );
    }

    #[test]
    fn resume_table_sanitizes_newlines_and_tabs() {
        let rows = [resume_row(
            "2026-08-14",
            "claude-code",
            Some("第一行\n第二行\ttab"),
            Some("C:/a\r\nb"),
            "ses_v1_abc",
        )];
        let output = render_session_resume_table(&rows);
        assert!(!output.contains('\t'));
        assert!(!output.contains('\r'));
        assert!(!output.ends_with('\n'));
        let body = output.lines().nth(1).unwrap();
        assert!(
            body.contains("第一行 第二行 tab"),
            "control chars not cleaned: {body:?}"
        );
        assert!(
            body.contains("C:/a  b"),
            "cwd control chars not cleaned: {body:?}"
        );
    }

    #[test]
    fn resume_table_empty_input_renders_empty_string() {
        assert_eq!(render_session_resume_table(&[]), "");
    }

    fn resume_row(
        date: &str,
        provider: &str,
        title: Option<&str>,
        cwd: Option<&str>,
        session: &str,
    ) -> SessionResumeTableRow {
        SessionResumeTableRow {
            date_ymd: date.to_string(),
            provider: provider.to_string(),
            title: title.map(str::to_string),
            working_directory: cwd.map(str::to_string),
            session_id: session.to_string(),
        }
    }
}
