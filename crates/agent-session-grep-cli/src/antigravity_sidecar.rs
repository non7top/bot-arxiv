//! Resume metadata for Antigravity sessions.
//!
//! The transcript carries neither the conversation id nor the workspace. The id is the
//! `brain/<uuid>` directory name; the workspace is recorded per prompt, keyed by that id, in
//! the shared `history.jsonl` that sits next to `brain/`. The title is in
//! `conversation_summaries.db`, also next to `brain/`.

use std::collections::{BTreeSet, HashMap};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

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

/// A summaries database larger than this is skipped, not partially read.
const SUMMARIES_MAX_BYTES: u64 = 512 * 1024 * 1024;

type TitleMap = Arc<HashMap<String, String>>;
/// (database length, modified time, WAL length) -> titles read at that state.
type TitleCache = HashMap<PathBuf, ((u64, Option<SystemTime>, u64), TitleMap)>;

fn title_cache() -> &'static Mutex<TitleCache> {
    static CACHE: OnceLock<Mutex<TitleCache>> = OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// Non-empty conversation titles of `conversation_summaries.db`, read from a private copy of the
/// database and its WAL so the provider's files are never opened for writing.
fn load_titles(db: &Path) -> Option<HashMap<String, String>> {
    let work = tempfile::tempdir().ok()?;
    let copy = work.path().join("summaries.db");
    std::fs::copy(db, &copy).ok()?;
    let wal = PathBuf::from(format!("{}-wal", db.display()));
    if wal.is_file() {
        std::fs::copy(&wal, work.path().join("summaries.db-wal")).ok()?;
    }
    let connection = rusqlite::Connection::open_with_flags(
        &copy,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .ok()?;
    let mut statement = connection
        .prepare("SELECT conversation_id, title FROM conversation_summaries")
        .ok()?;
    let rows = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .ok()?;
    let mut titles = HashMap::new();
    for (id, title) in rows.flatten() {
        let title = title.trim();
        if !title.is_empty() {
            titles.insert(id, title.to_string());
        }
    }
    Some(titles)
}

fn summary_titles(root: &Path) -> Option<TitleMap> {
    let db = root.join("conversation_summaries.db");
    let meta = std::fs::metadata(&db).ok()?;
    if !meta.is_file() || meta.len() > SUMMARIES_MAX_BYTES {
        return None;
    }
    let wal_len = std::fs::metadata(format!("{}-wal", db.display())).map_or(0, |m| m.len());
    let state = (meta.len(), meta.modified().ok(), wal_len);
    let mut cache = title_cache().lock().ok()?;
    if let Some((cached_state, titles)) = cache.get(&db)
        && *cached_state == state
    {
        return Some(titles.clone());
    }
    let titles = Arc::new(load_titles(&db)?);
    cache.insert(db, (state, titles.clone()));
    Some(titles)
}

/// Title Antigravity gave the conversation of a transcript, from `conversation_summaries.db`
/// next to `brain/`. The transcripts carry no title.
pub(crate) fn title(source_path: &Path) -> Option<String> {
    let (root, conversation_id) = locate(source_path)?;
    summary_titles(&root)?.get(&conversation_id).cloned()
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

    fn summaries(dir: &Path, wal: bool) -> rusqlite::Connection {
        let connection =
            rusqlite::Connection::open(dir.join("antigravity-cli/conversation_summaries.db"))
                .expect("open summaries");
        if wal {
            connection
                .pragma_update(None, "journal_mode", "wal")
                .expect("wal");
        }
        connection
            .execute_batch(
                "CREATE TABLE conversation_summaries (conversation_id TEXT, title TEXT NOT NULL DEFAULT '', preview TEXT NOT NULL DEFAULT '');",
            )
            .expect("create table");
        connection
    }

    fn set_title(connection: &rusqlite::Connection, id: &str, title: &str) {
        connection
            .execute(
                "INSERT INTO conversation_summaries (conversation_id, title) VALUES (?1, ?2)",
                (id, title),
            )
            .expect("insert");
    }

    #[test]
    fn title_comes_from_the_summaries_of_the_matching_conversation() {
        let dir = tempfile::tempdir().expect("tempdir");
        let transcript = layout(dir.path());
        let connection = summaries(dir.path(), false);
        set_title(&connection, OTHER, "Other title");
        set_title(&connection, ID, "  Fix the widget parser  ");
        assert_eq!(title(&transcript).as_deref(), Some("Fix the widget parser"));
    }

    #[test]
    fn empty_title_or_missing_database_gives_no_title() {
        let dir = tempfile::tempdir().expect("tempdir");
        let transcript = layout(dir.path());
        assert_eq!(title(&transcript), None);
        let connection = summaries(dir.path(), false);
        set_title(&connection, ID, "   ");
        assert_eq!(title(&transcript), None);
    }

    #[test]
    fn title_still_in_the_wal_is_read_and_a_changed_database_is_reloaded() {
        let dir = tempfile::tempdir().expect("tempdir");
        let transcript = layout(dir.path());
        let connection = summaries(dir.path(), true);
        set_title(&connection, ID, "First");
        // The connection stays open, so the row is in the -wal file, not the main file.
        assert_eq!(title(&transcript).as_deref(), Some("First"));
        connection
            .execute(
                "UPDATE conversation_summaries SET title = 'Second, longer'",
                [],
            )
            .expect("update");
        assert_eq!(title(&transcript).as_deref(), Some("Second, longer"));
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
