//! Resume metadata for Antigravity sessions.
//!
//! The transcript carries neither the conversation id nor the workspace. The id is the
//! `brain/<uuid>` directory name; the workspace is recorded per prompt, keyed by that id, in
//! the shared `history.jsonl` that sits next to `brain/`.

use std::collections::BTreeSet;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use agent_session_grep_ports::{MetadataResolution, ProviderSessionObservation};

/// A history file larger than this is skipped, not partially read.
const HISTORY_MAX_BYTES: u64 = 64 * 1024 * 1024;

/// `<antigravity-cli dir>` and the conversation uuid of a transcript path under `brain/<uuid>/`.
fn locate(source_path: &Path) -> Option<(PathBuf, String)> {
    let parts: Vec<Component> = source_path.components().collect();
    let brain = parts.iter().rposition(|part| part.as_os_str() == "brain")?;
    if brain == 0 || parts[brain - 1].as_os_str() != "antigravity-cli" {
        return None;
    }
    let uuid = parts.get(brain + 1)?.as_os_str().to_str()?;
    if !is_conversation_id(uuid) {
        return None;
    }
    let root: PathBuf = parts[..brain].iter().collect();
    Some((root, uuid.to_string()))
}

fn is_conversation_id(value: &str) -> bool {
    value.len() == 36
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
}

/// Workspaces `history.jsonl` records for one conversation.
fn workspaces_in_history(history: &Path, conversation_id: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let Ok(file) = std::fs::File::open(history) else {
        return found;
    };
    if file
        .metadata()
        .map_or(true, |meta| meta.len() > HISTORY_MAX_BYTES)
    {
        return found;
    }
    let mut bytes = Vec::new();
    if file
        .take(HISTORY_MAX_BYTES)
        .read_to_end(&mut bytes)
        .is_err()
    {
        return found;
    }
    for line in String::from_utf8_lossy(&bytes).lines() {
        let Ok(record) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        if record.get("conversationId").and_then(|v| v.as_str()) != Some(conversation_id) {
            continue;
        }
        if let Some(workspace) = record.get("workspace").and_then(|v| v.as_str())
            && !workspace.trim().is_empty()
        {
            found.insert(workspace.to_string());
        }
    }
    found
}

/// Resume observation for a transcript under `~/.gemini/antigravity-cli/brain/<uuid>/`, or
/// `None` when the path is not in that layout.
pub(crate) fn observe(source_path: &Path) -> Option<ProviderSessionObservation> {
    let (root, conversation_id) = locate(source_path)?;
    let workspaces = workspaces_in_history(&root.join("history.jsonl"), &conversation_id);
    let original_working_directory = match workspaces.len() {
        0 => MetadataResolution::Missing,
        1 => MetadataResolution::Resolved(workspaces.into_iter().next().unwrap_or_default()),
        _ => MetadataResolution::Ambiguous,
    };
    let pair_observed = matches!(original_working_directory, MetadataResolution::Resolved(_));
    Some(ProviderSessionObservation {
        provider_session_id: MetadataResolution::Resolved(conversation_id),
        original_working_directory,
        pair_observed,
        multi_session: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "11111111-2222-4333-8444-555555555555";
    const OTHER: &str = "66666666-7777-4888-8999-aaaaaaaaaaaa";

    fn layout(dir: &Path) -> PathBuf {
        let transcript = dir
            .join("antigravity-cli/brain")
            .join(ID)
            .join(".system_generated/logs/transcript.jsonl");
        std::fs::create_dir_all(transcript.parent().expect("parent")).expect("create dirs");
        std::fs::write(&transcript, "").expect("write transcript");
        transcript
    }

    fn write_history(dir: &Path, lines: &[String]) {
        std::fs::write(dir.join("antigravity-cli/history.jsonl"), lines.join("\n"))
            .expect("write history");
    }

    fn record(id: &str, workspace: &str) -> String {
        serde_json::json!({"display": "x", "timestamp": 1, "workspace": workspace, "conversationId": id})
            .to_string()
    }

    #[test]
    fn resolves_workspace_for_the_matching_conversation() {
        let dir = tempfile::tempdir().expect("tempdir");
        let transcript = layout(dir.path());
        write_history(
            dir.path(),
            &[
                record(OTHER, "/work/other"),
                record(ID, "/work/demo"),
                record(ID, "/work/demo"),
            ],
        );
        let observation = observe(&transcript).expect("antigravity layout");
        assert_eq!(
            observation.original_working_directory,
            MetadataResolution::Resolved("/work/demo".to_string())
        );
        assert_eq!(
            observation.provider_session_id,
            MetadataResolution::Resolved(ID.to_string())
        );
        assert!(observation.pair_observed);
    }

    #[test]
    fn two_workspaces_for_one_conversation_are_ambiguous() {
        let dir = tempfile::tempdir().expect("tempdir");
        let transcript = layout(dir.path());
        write_history(dir.path(), &[record(ID, "/work/a"), record(ID, "/work/b")]);
        let observation = observe(&transcript).expect("antigravity layout");
        assert_eq!(
            observation.original_working_directory,
            MetadataResolution::Ambiguous
        );
        assert!(!observation.pair_observed);
    }

    #[test]
    fn missing_history_leaves_workspace_missing_but_keeps_the_id() {
        let dir = tempfile::tempdir().expect("tempdir");
        let transcript = layout(dir.path());
        let observation = observe(&transcript).expect("antigravity layout");
        assert_eq!(
            observation.original_working_directory,
            MetadataResolution::Missing
        );
        assert_eq!(
            observation.provider_session_id,
            MetadataResolution::Resolved(ID.to_string())
        );
        assert!(!observation.pair_observed);
    }

    #[test]
    fn paths_outside_the_antigravity_layout_are_ignored() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert!(observe(&dir.path().join("brain").join(ID).join("t.jsonl")).is_none());
        assert!(observe(&dir.path().join("antigravity-cli/brain/not-a-uuid/t.jsonl")).is_none());
    }
}
