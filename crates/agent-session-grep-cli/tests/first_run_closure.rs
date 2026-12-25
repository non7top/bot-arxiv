//! B3 首用闭环回归（真实二进制集成测试）。
//!
//! 覆盖四件事：
//! 1. 缺库读命令 fail-closed：`catalog_error`（exit 6）、不创建任何文件、
//!    错误里附一条准确的显式 `sync --discover` 指令；
//! 2. 默认库路径解析：`--db` 显式优先；未给时用平台默认 data 目录下的
//!    `asg.db`（与 `config paths` 同源）；解析失败给可执行指引；
//! 3. `sync --discover` 零发现时明确要求显式指定源，而不是让用户猜"为什么
//!    零结果"；
//! 4. human `search` 已满足的标题/项目/provider/时间/命中文本/可采取动作
//!    投影用回归测试锁定（不改投影）。
//!
//! 隔离：所有用例都在临时 HOME / APPDATA / XDG 根下运行真实二进制，绝不触碰
//! 真实用户目录，也不依赖任何预置数据。

use std::path::PathBuf;
use std::process::{Command, Output};

/// 刚构建出的 `agent-session-grep` 二进制（Cargo 为集成测试注入）。
const BIN: &str = env!("CARGO_BIN_EXE_agent-session-grep");
/// 固定应用时钟（与 e2e.rs 一致），输出只依赖夹具数据与注入时钟。
const CLOCK_MS: &str = "1787616000000";

/// 隔离沙箱：一个临时目录同时充当 HOME / USERPROFILE（provider 发现）与
/// Windows APPDATA/LOCALAPPDATA、Unix XDG 根（默认库路径解析）。
struct Sandbox {
    dir: tempfile::TempDir,
    home: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let home = dir.path().join("home");
        std::fs::create_dir_all(&home).expect("create isolated home");
        Sandbox { dir, home }
    }

    fn cmd(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(BIN);
        cmd.args(args)
            .env("HOME", &self.home)
            .env("USERPROFILE", &self.home)
            .env("ASG_CLOCK_MS", CLOCK_MS);
        #[cfg(windows)]
        {
            cmd.env("APPDATA", self.home.join("AppData").join("Roaming"));
            cmd.env("LOCALAPPDATA", self.home.join("AppData").join("Local"));
        }
        #[cfg(not(windows))]
        {
            cmd.env("XDG_CONFIG_HOME", self.home.join(".config"));
            cmd.env("XDG_DATA_HOME", self.home.join(".local").join("share"));
            cmd.env("XDG_CACHE_HOME", self.home.join(".cache"));
        }
        cmd
    }

    fn run(&self, args: &[&str]) -> Output {
        self.cmd(args)
            .output()
            .expect("failed to spawn agent-session-grep binary")
    }

    /// 平台默认库路径——与 CLI `config paths` 报告的 data 目录同源。
    fn default_db(&self) -> PathBuf {
        #[cfg(windows)]
        {
            self.home
                .join("AppData")
                .join("Local")
                .join("AgentSessions")
                .join("data")
                .join("asg.db")
        }
        #[cfg(target_os = "macos")]
        {
            self.home
                .join("Library")
                .join("Application Support")
                .join("AgentSessions")
                .join("data")
                .join("asg.db")
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            self.home
                .join(".local")
                .join("share")
                .join("agentsessions")
                .join("asg.db")
        }
        #[cfg(not(any(windows, unix)))]
        {
            self.home.join(".agentsessions").join("data").join("asg.db")
        }
    }
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn first_frame(out: &Output) -> serde_json::Value {
    let text = stdout(out);
    serde_json::from_str(text.lines().next().expect("at least one stdout line"))
        .expect("first stdout line is a JSON frame")
}

#[test]
fn read_on_missing_catalog_fails_closed_without_writing() {
    let sb = Sandbox::new();
    let db = sb
        .dir
        .path()
        .join("nested")
        .join("missing")
        .join("catalog.db");
    let db_s = db.to_string_lossy().into_owned();

    // robot 模式：契约点是 catalog_error（exit 6）+ 可执行的 sync 指令。
    let out = sb.run(&["--db", &db_s, "--robot", "status"]);
    assert_eq!(out.status.code(), Some(6), "stderr={}", stderr(&out));
    let frame = first_frame(&out);
    assert_eq!(frame["ok"], false, "{frame}");
    assert_eq!(frame["error"]["code"], "catalog_error", "{frame}");
    let message = frame["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("sync --discover"),
        "缺库错误必须附一条显式 sync 指令: {frame}"
    );

    // human 模式：报错走 stderr（本地、不脱敏），指令必须带准确的库路径。
    let out = sb.run(&["--db", &db_s, "status"]);
    assert_eq!(out.status.code(), Some(6), "stderr={}", stderr(&out));
    let err = stderr(&out);
    assert!(err.contains("catalog does not exist"), "stderr={err}");
    let expected = format!("agent-session-grep --db {db_s} sync --discover");
    assert!(err.contains(&expected), "stderr={err}");

    // fail-closed：读命令不写盘——库文件、父目录都不允许出现。
    assert!(!db.exists(), "read must not create the catalog file");
    assert!(
        !db.parent().expect("db has a parent").exists(),
        "read must not create the data directory"
    );
}

#[test]
fn doctor_on_missing_catalog_gives_sync_guidance_without_writing() {
    // doctor 也是读路径（B3 补漏）：缺库时与常规读命令同一条 fail-closed
    // 指引——catalog_error（exit 6）+ 显式 sync 指令，且不创建库或父目录；
    // 不再回落成无指引的掩码错误（`数据库内部错误`）。
    let sb = Sandbox::new();
    let db = sb
        .dir
        .path()
        .join("nested")
        .join("missing")
        .join("doctor.db");
    let db_s = db.to_string_lossy().into_owned();

    // robot：单帧 catalog_error + 可执行 sync 指令。
    let out = sb.run(&["--db", &db_s, "--robot", "doctor"]);
    assert_eq!(out.status.code(), Some(6), "stderr={}", stderr(&out));
    let frame = first_frame(&out);
    assert_eq!(frame["command"], "doctor", "{frame}");
    assert_eq!(frame["error"]["code"], "catalog_error", "{frame}");
    let message = frame["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("sync --discover"),
        "doctor 缺库必须附一条显式 sync 指令: {frame}"
    );

    // human：`doctor --db <path>`（--db 可在命令名后）给同一准确指令。
    let out = sb.run(&["doctor", "--db", &db_s]);
    assert_eq!(out.status.code(), Some(6), "stderr={}", stderr(&out));
    let err = stderr(&out);
    assert!(err.contains("catalog does not exist"), "stderr={err}");
    let expected = format!("agent-session-grep --db {db_s} sync --discover");
    assert!(err.contains(&expected), "stderr={err}");

    // fail-closed：库文件、父目录都不允许出现。
    assert!(!db.exists(), "doctor must not create the catalog file");
    assert!(
        !db.parent().expect("db has a parent").exists(),
        "doctor must not create the data directory"
    );
}

#[test]
fn explicit_db_wins_and_absent_db_uses_platform_default() {
    let sb = Sandbox::new();
    let default_db = sb.default_db();
    let default_s = default_db.to_string_lossy().into_owned();

    // 未给 --db：解析到平台默认 data 目录下的 asg.db，并且 fail-closed 不写盘。
    let out = sb.run(&["status"]);
    assert_eq!(out.status.code(), Some(6), "stderr={}", stderr(&out));
    let err = stderr(&out);
    assert!(
        err.contains(&default_s),
        "缺 --db 时错误必须指向平台默认库路径 {default_s}: {err}"
    );
    assert!(
        !default_db.exists(),
        "reads must not create the default catalog"
    );
    assert!(
        !default_db.parent().expect("db has a parent").exists(),
        "reads must not create the default data directory"
    );

    // 显式 --db 优先：错误信息指向显式路径，默认路径不再出现。
    let explicit = sb.dir.path().join("explicit").join("other.db");
    let explicit_s = explicit.to_string_lossy().into_owned();
    let out = sb.run(&["--db", &explicit_s, "status"]);
    assert_eq!(out.status.code(), Some(6), "stderr={}", stderr(&out));
    let err = stderr(&out);
    assert!(err.contains(&explicit_s), "stderr={err}");
    assert!(
        !err.contains(&default_s),
        "explicit --db must take priority: {err}"
    );
}

#[test]
fn unresolvable_default_path_gives_actionable_guidance() {
    let sb = Sandbox::new();
    let mut cmd = sb.cmd(&["--robot", "status"]);
    #[cfg(windows)]
    {
        cmd.env_remove("APPDATA");
        cmd.env_remove("LOCALAPPDATA");
    }
    #[cfg(not(windows))]
    {
        cmd.env_remove("HOME");
        cmd.env_remove("XDG_CONFIG_HOME");
        cmd.env_remove("XDG_DATA_HOME");
        cmd.env_remove("XDG_CACHE_HOME");
    }
    let out = cmd
        .output()
        .expect("failed to spawn agent-session-grep binary");
    assert_eq!(out.status.code(), Some(2), "stderr={}", stderr(&out));
    let frame = first_frame(&out);
    assert_eq!(frame["error"]["code"], "invalid_request", "{frame}");
    let message = frame["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("--db") && message.contains("pass `--db <path>`"),
        "a failed default path resolution must give explicit --db guidance: {frame}"
    );
}

#[test]
fn sync_discover_zero_sources_says_to_specify_one_explicitly() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("discover.db");
    let db_s = db.to_string_lossy().into_owned();

    // robot：零发现仍是合法空成功，但 warnings 必须给出可执行的"指定源"指引。
    let out = sb.run(&["--db", &db_s, "--robot", "sync", "--discover"]);
    assert!(out.status.success(), "stderr={}", stderr(&out));
    let frame = first_frame(&out);
    assert_eq!(frame["data"]["sources"], 0, "{frame}");
    let warnings = frame["warnings"].as_array().expect("warnings array");
    assert!(
        warnings
            .iter()
            .any(|w| w.as_str().is_some_and(|w| w.contains("sync <file>"))),
        "零发现必须明确要求显式指定源: {frame}"
    );

    // human：stderr 给指引；stdout 不再谎称"源文件未变化"。
    let out = sb.run(&["--db", &db_s, "sync", "--discover"]);
    assert!(out.status.success(), "stderr={}", stderr(&out));
    assert!(
        stderr(&out).contains("name the source files explicitly"),
        "stderr={}",
        stderr(&out)
    );
    let text = stdout(&out);
    assert!(text.contains("sources: 0"), "{text}");
    assert!(
        !text.contains("the source files did not change"),
        "zero discovery must not claim the source files did not change: {text}"
    );
}

#[test]
fn human_search_projection_stays_readable() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("search.db");
    let db_s = db.to_string_lossy().into_owned();

    // 合成 Claude fixture：provider 原生 session id + cwd + 独特正文。
    let project = sb.home.join(".claude").join("projects").join("demo");
    std::fs::create_dir_all(&project).expect("create claude project root");
    let fixture = project.join("s1.jsonl");
    let fixture_line = r#"{"type":"user","uuid":"11111111-1111-4111-8111-111111111111","parentUuid":null,"sessionId":"22222222-2222-4222-8222-222222222222","timestamp":"2026-08-14T01:00:00.000Z","cwd":"C:/dev/first-run","message":{"role":"user","content":"first-run closure needle"}}"#;
    std::fs::write(&fixture, format!("{fixture_line}\n")).expect("write claude fixture");
    let fixture_s = fixture.to_string_lossy().into_owned();

    let synced = sb.run(&["--db", &db_s, "--robot", "sync", &fixture_s]);
    assert!(synced.status.success(), "stderr={}", stderr(&synced));
    let frame = first_frame(&synced);
    assert!(
        frame["data"]["emitted"].as_u64().unwrap_or(0) >= 1,
        "{frame}"
    );

    let out = sb.run(&["--db", &db_s, "search", "closure"]);
    assert!(out.status.success(), "stderr={}", stderr(&out));
    let text = stdout(&out);

    // Frozen five-column projection (human.rs): Date | Provider | Title | Working dir | Session ID.
    for header in ["Date", "Provider", "Title", "Working dir", "Session ID"] {
        assert!(
            text.contains(header),
            "human search must keep the five-column projection (missing {header}): {text}"
        );
    }
    // 时间 / provider / 项目（工作目录）/ 命中文本（标题列 = 最高相关度命中的
    // 正文前缀，即该版式上的"命中片段"投影）都必须直接可读。
    assert!(text.contains("2026-08-14"), "{text}");
    assert!(text.contains("claude-code"), "{text}");
    assert!(text.contains("C:/dev/first-run"), "{text}");
    assert!(text.contains("first-run"), "{text}");
    // 可采取的动作：wire-id 命令可直接复制（表里的原生 Session ID 不是 wire id）。
    assert!(text.contains("Next steps"), "{text}");
    assert!(text.contains("show msg_v1_"), "{text}");
    assert!(text.contains("context ses_v1_"), "{text}");
}

#[test]
fn human_search_shows_antigravity_workspace_and_prompt_title() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("agy.db");
    let db_s = db.to_string_lossy().into_owned();

    let id = "11111111-2222-4333-8444-555555555555";
    let root = sb.home.join(".gemini").join("antigravity-cli");
    let logs = root
        .join("brain")
        .join(id)
        .join(".system_generated")
        .join("logs");
    std::fs::create_dir_all(&logs).expect("create antigravity logs dir");
    let transcript = logs.join("transcript.jsonl");
    let step = r#"{"step_index":0,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","created_at":"2026-08-14T01:00:00Z","content":"<USER_REQUEST>\nrefactor the widget parser\n</USER_REQUEST>\n<ADDITIONAL_METADATA>\nlocal time\n</ADDITIONAL_METADATA>"}"#;
    std::fs::write(&transcript, format!("{step}\n")).expect("write transcript");
    let history = format!(
        "{{\"display\":\"x\",\"timestamp\":1,\"workspace\":\"/w/demo\",\"conversationId\":\"{id}\"}}\n"
    );
    std::fs::write(root.join("history.jsonl"), history).expect("write history");
    let transcript_s = transcript.to_string_lossy().into_owned();

    let synced = sb.run(&["--db", &db_s, "--robot", "sync", &transcript_s]);
    assert!(
        synced.status.success(),
        "stdout={} stderr={}",
        stdout(&synced),
        stderr(&synced)
    );

    let out = sb.run(&["--db", &db_s, "search", "widget"]);
    assert!(out.status.success(), "stderr={}", stderr(&out));
    let text = stdout(&out);
    assert!(text.contains("/w/demo"), "{text}");
    assert!(text.contains(id), "{text}");
    assert!(text.contains("refactor th"), "{text}");
    assert!(!text.contains("USER_REQUEST"), "{text}");
}

#[test]
fn antigravity_summary_title_names_the_session() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("agy-title.db");
    let db_s = db.to_string_lossy().into_owned();

    let id = "11111111-2222-4333-8444-555555555555";
    let root = sb.home.join(".gemini").join("antigravity-cli");
    let logs = root
        .join("brain")
        .join(id)
        .join(".system_generated")
        .join("logs");
    std::fs::create_dir_all(&logs).expect("create antigravity logs dir");
    let transcript = logs.join("transcript.jsonl");
    let step = r#"{"step_index":0,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","created_at":"2026-08-14T01:00:00Z","content":"refactor the widget parser"}"#;
    std::fs::write(&transcript, format!("{step}\n")).expect("write transcript");
    let summaries =
        rusqlite::Connection::open(root.join("conversation_summaries.db")).expect("open summaries");
    summaries
        .execute_batch(
            "CREATE TABLE conversation_summaries (conversation_id TEXT, title TEXT NOT NULL DEFAULT '');
             INSERT INTO conversation_summaries VALUES ('11111111-2222-4333-8444-555555555555', 'Widget parser cleanup');",
        )
        .expect("fill summaries");
    drop(summaries);

    let synced = sb.run(&[
        "--db",
        &db_s,
        "--robot",
        "sync",
        &transcript.to_string_lossy(),
    ]);
    assert!(
        synced.status.success(),
        "stdout={} stderr={}",
        stdout(&synced),
        stderr(&synced)
    );
    let out = sb.run(&["--db", &db_s, "search", "widget"]);
    assert!(out.status.success(), "stderr={}", stderr(&out));
    let text = stdout(&out);
    assert!(text.contains("Widget pars"), "{text}");
    assert!(!text.contains("refactor th"), "{text}");
}

#[test]
fn antigravity_discover_indexes_prompt_history_without_duplicating_transcripts() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("agy-history.db");
    let db_s = db.to_string_lossy().into_owned();

    let id = "11111111-2222-4333-8444-555555555555";
    let root = sb.home.join(".gemini").join("antigravity-cli");
    let logs = root
        .join("brain")
        .join(id)
        .join(".system_generated")
        .join("logs");
    std::fs::create_dir_all(&logs).expect("create antigravity logs dir");
    let step = r#"{"step_index":0,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","created_at":"2026-08-14T01:00:00Z","content":"refactor the widget parser"}"#;
    std::fs::write(logs.join("transcript.jsonl"), format!("{step}\n")).expect("write transcript");
    let history = [
        format!(
            r#"{{"display":"refactor the widget parser","timestamp":1786669200000,"workspace":"/w/demo","conversationId":"{id}"}}"#
        ),
        format!(
            r#"{{"display":"/zebra-command","timestamp":1786669260000,"workspace":"/w/demo","conversationId":"{id}","type":"slash_command"}}"#
        ),
        r#"{"display":"orphan-prompt-quokka","timestamp":1786669320000,"workspace":"/w/elsewhere"}"#
            .to_string(),
    ];
    std::fs::write(
        root.join("history.jsonl"),
        format!("{}\n", history.join("\n")),
    )
    .expect("write history");

    for _ in 0..2 {
        let synced = sb.run(&["--db", &db_s, "--robot", "sync", "--discover"]);
        assert!(
            synced.status.success(),
            "stdout={} stderr={}",
            stdout(&synced),
            stderr(&synced)
        );
    }

    let count = |term: &str| -> usize {
        let out = sb.run(&["--db", &db_s, "--robot", "search", term]);
        assert!(out.status.success(), "stderr={}", stderr(&out));
        let frame: serde_json::Value =
            serde_json::from_str(stdout(&out).lines().next().expect("search output"))
                .expect("search json");
        frame["data"]["hits"].as_array().map_or(0, Vec::len)
    };
    assert_eq!(count("zebra"), 1, "slash command comes from history");
    assert_eq!(
        count("quokka"),
        1,
        "prompt without a conversation comes from history"
    );
    assert_eq!(
        count("widget"),
        1,
        "a prompt the transcript holds is not indexed twice"
    );

    let conn = rusqlite::Connection::open(&db).expect("open db");
    let sessions: i64 = conn
        .query_row("SELECT COUNT(*) FROM session_activity", [], |row| {
            row.get(0)
        })
        .expect("count sessions");
    assert_eq!(
        sessions, 3,
        "the conversation plus one history session per workspace"
    );
}

#[test]
fn context_of_a_session_with_a_broken_line_succeeds_with_a_warning() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("broken-line.db");
    let db_s = db.to_string_lossy().into_owned();

    let id = "11111111-2222-4333-8444-555555555555";
    let logs = sb
        .home
        .join(".gemini")
        .join("antigravity-cli")
        .join("brain")
        .join(id)
        .join(".system_generated")
        .join("logs");
    std::fs::create_dir_all(&logs).expect("create antigravity logs dir");
    let transcript = logs.join("transcript.jsonl");
    let body = [
        r#"{"step_index":0,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","created_at":"2026-08-14T01:00:00Z","content":"first question"}"#,
        r#"{"step_index":1,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-08-14T01:00:01Z","content":"first answer"#,
        r#"{"step_index":2,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-08-14T01:00:02Z","content":"second answer"}"#,
    ];
    std::fs::write(&transcript, format!("{}\n", body.join("\n"))).expect("write transcript");

    let synced = sb.run(&[
        "--db",
        &db_s,
        "--robot",
        "sync",
        &transcript.to_string_lossy(),
    ]);
    assert!(
        synced.status.success(),
        "stdout={} stderr={}",
        stdout(&synced),
        stderr(&synced)
    );
    let sync_frame = serde_json::from_str::<serde_json::Value>(
        stdout(&synced).lines().next().expect("sync output"),
    )
    .expect("sync json");
    assert_eq!(sync_frame["data"]["skipped"], 1, "{sync_frame}");

    let session: String = rusqlite::Connection::open(&db)
        .expect("open catalog")
        .query_row(
            "SELECT session_id FROM message_placements ORDER BY session_id LIMIT 1",
            [],
            |row| row.get(0),
        )
        .expect("a session placement");
    let context = sb.run(&[
        "--db", &db_s, "--robot", "context", "--policy", "full", &session,
    ]);
    assert!(
        context.status.success(),
        "stdout={} stderr={}",
        stdout(&context),
        stderr(&context)
    );
    let frame = serde_json::from_str::<serde_json::Value>(
        stdout(&context).lines().next().expect("context output"),
    )
    .expect("context json");
    assert_eq!(
        frame["data"]["messages"].as_array().map(Vec::len),
        Some(2),
        "{frame}"
    );
    let warnings = frame["warnings"].as_array().expect("warnings array");
    assert!(
        warnings
            .iter()
            .any(|w| w.as_str().is_some_and(|w| w.contains("skipped lines"))),
        "{frame}"
    );
}

#[test]
fn context_notes_count_skipped_cut_and_duplicate_sources_and_mark_unrecorded_ones() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("source-notes.db");
    let db_s = db.to_string_lossy().into_owned();

    let logs_of = |id: &str| {
        let logs = sb
            .home
            .join(".gemini")
            .join("antigravity-cli")
            .join("brain")
            .join(id)
            .join(".system_generated")
            .join("logs");
        std::fs::create_dir_all(&logs).expect("create antigravity logs dir");
        logs
    };
    let user = r#"{"step_index":0,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","created_at":"2026-08-14T01:00:00Z","content":"a question"}"#;
    let cut = r#"{"step_index":1,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-08-14T01:00:01Z","content":"an answer","thinking":"long\n<truncated 4 chars>\ntail","truncated_fields":["thinking"]}"#;
    let broken = r#"{"step_index":2,"source":"MODEL","type":"PLANNER_RESPONSE","content":"cut off"#;

    let lossy_id = "11111111-2222-4333-8444-555555555555";
    let lossy = logs_of(lossy_id).join("transcript.jsonl");
    std::fs::write(&lossy, format!("{user}\n{cut}\n{broken}\n")).expect("write lossy transcript");

    let copied_id = "66666666-7777-4888-8999-aaaaaaaaaaaa";
    let copied_dir = logs_of(copied_id);
    let clean = format!("{user}\n");
    let copied = [
        copied_dir.join("transcript.jsonl"),
        copied_dir.join("transcript.copy.jsonl"),
    ];
    for path in &copied {
        std::fs::write(path, &clean).expect("write copy");
    }

    let mut sync_args = vec!["--db", db_s.as_str(), "--robot", "sync"];
    let paths: Vec<String> = std::iter::once(&lossy)
        .chain(copied.iter())
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    sync_args.extend(paths.iter().map(String::as_str));
    let synced = sb.run(&sync_args);
    assert!(
        synced.status.success(),
        "stdout={} stderr={}",
        stdout(&synced),
        stderr(&synced)
    );

    let notes_of = |id: &str| -> serde_json::Value {
        let session: String = rusqlite::Connection::open(&db)
            .expect("open catalog")
            .query_row(
                "SELECT mp.session_id FROM message_placements mp
                 JOIN source_placement_membership sp ON sp.placement_id = mp.placement_id
                 WHERE sp.source_path LIKE ?1 LIMIT 1",
                [format!("%{id}%")],
                |row| row.get(0),
            )
            .expect("a session placement");
        let context = sb.run(&[
            "--db", &db_s, "--robot", "context", "--policy", "full", &session,
        ]);
        assert!(
            context.status.success(),
            "stdout={} stderr={}",
            stdout(&context),
            stderr(&context)
        );
        let frame = serde_json::from_str::<serde_json::Value>(
            stdout(&context).lines().next().expect("context output"),
        )
        .expect("context json");
        frame["data"]["source_notes"].clone()
    };

    assert_eq!(
        notes_of(lossy_id),
        serde_json::json!({
            "sources": 1, "recorded": 1, "skipped_records": 1, "truncated_fields": 1,
            "duplicate_sources": 0, "partial_sources": 1
        })
    );
    assert_eq!(
        notes_of(copied_id),
        serde_json::json!({
            "sources": 2, "recorded": 2, "skipped_records": 0, "truncated_fields": 0,
            "duplicate_sources": 1, "partial_sources": 0
        })
    );

    // Rows scanned before the facts were kept: unknown, not zero.
    rusqlite::Connection::open(&db)
        .expect("open catalog")
        .execute(
            "UPDATE source_scans SET skipped_records = NULL, truncated_fields = NULL",
            [],
        )
        .expect("forget the facts");
    assert_eq!(
        notes_of(lossy_id),
        serde_json::json!({
            "sources": 1, "recorded": 0, "skipped_records": 0, "truncated_fields": 0,
            "duplicate_sources": 0, "partial_sources": 1
        })
    );
}

#[test]
fn sessions_lists_newest_activity_first_with_filters_and_paging() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("sessions.db");
    let db_s = db.to_string_lossy().into_owned();

    let project = sb.home.join(".claude").join("projects").join("demo");
    std::fs::create_dir_all(&project).expect("create claude project root");
    let line = |sid: &str, uuid: &str, parent: &str, stamp: &str, text: &str| {
        format!(
            r#"{{"type":"user","uuid":"{uuid}","parentUuid":{parent},"sessionId":"{sid}","timestamp":"{stamp}","cwd":"/work/demo","message":{{"role":"user","content":"{text}"}}}}"#
        )
    };
    let older = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
    let newer = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";
    let files = [
        (
            older,
            [
                line(
                    older,
                    "a1",
                    "null",
                    "2026-08-10T01:00:00.000Z",
                    "older question",
                ),
                line(
                    older,
                    "a2",
                    "\"a1\"",
                    "2026-08-10T02:00:00.000Z",
                    "older follow up",
                ),
            ],
        ),
        (
            newer,
            [
                line(
                    newer,
                    "b1",
                    "null",
                    "2026-08-14T01:00:00.000Z",
                    "newer question",
                ),
                line(
                    newer,
                    "b2",
                    "\"b1\"",
                    "2026-08-14T03:00:00.000Z",
                    "newer follow up",
                ),
            ],
        ),
    ];
    let mut paths = Vec::new();
    for (sid, body) in &files {
        let path = project.join(format!("{sid}.jsonl"));
        std::fs::write(&path, format!("{}\n", body.join("\n"))).expect("write transcript");
        paths.push(path.to_string_lossy().into_owned());
    }
    let mut sync_args = vec!["--db", db_s.as_str(), "--robot", "sync"];
    sync_args.extend(paths.iter().map(String::as_str));
    let synced = sb.run(&sync_args);
    assert!(synced.status.success(), "{}", stderr(&synced));

    let frame = |args: &[&str]| -> serde_json::Value {
        let mut full = vec!["--db", db_s.as_str(), "--robot", "sessions"];
        full.extend_from_slice(args);
        let out = sb.run(&full);
        assert!(
            out.status.success(),
            "stdout={} stderr={}",
            stdout(&out),
            stderr(&out)
        );
        serde_json::from_str(stdout(&out).lines().next().expect("frame")).expect("json")
    };

    let all = frame(&[]);
    let sessions = all["data"]["sessions"].as_array().expect("sessions");
    assert_eq!(sessions.len(), 2, "{all}");
    assert_eq!(
        sessions[0]["last_timestamp"], "2026-08-14T03:00:00.000Z",
        "{all}"
    );
    assert_eq!(
        sessions[0]["first_timestamp"], "2026-08-14T01:00:00.000Z",
        "{all}"
    );
    assert_eq!(sessions[0]["message_count"], 2, "{all}");
    assert_eq!(sessions[0]["provider"], "claude-code", "{all}");
    assert_eq!(
        sessions[1]["last_timestamp"], "2026-08-10T02:00:00.000Z",
        "{all}"
    );
    assert!(
        sessions[0]["title"]
            .as_str()
            .is_some_and(|title| title.contains("newer question")),
        "{all}"
    );
    assert!(sessions[0]["id"].as_str().unwrap().starts_with("ses_v1_"));

    let since = frame(&["--since", "2026-08-12T00:00:00Z"]);
    let kept = since["data"]["sessions"].as_array().expect("sessions");
    assert_eq!(kept.len(), 1, "{since}");
    assert_eq!(kept[0]["id"], sessions[0]["id"]);

    let other_provider = frame(&["--provider", "codex"]);
    assert_eq!(
        other_provider["data"]["sessions"].as_array().map(Vec::len),
        Some(0),
        "{other_provider}"
    );

    let first_page = frame(&["--max-items", "1"]);
    assert_eq!(first_page["data"]["sessions"][0]["id"], sessions[0]["id"]);
    assert_eq!(first_page["page"]["has_more"], true, "{first_page}");
    let cursor = first_page["page"]["next_cursor"]
        .as_str()
        .expect("next cursor")
        .to_string();
    let second_page = frame(&["--max-items", "1", "--cursor", &cursor]);
    assert_eq!(second_page["data"]["sessions"][0]["id"], sessions[1]["id"]);
    assert_eq!(second_page["page"]["has_more"], false, "{second_page}");
}

#[test]
fn claude_transcript_with_many_bad_lines_is_still_indexed() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("claude-bad-lines.db");
    let db_s = db.to_string_lossy().into_owned();

    let project = sb.home.join(".claude").join("projects").join("demo");
    std::fs::create_dir_all(&project).expect("create claude project root");
    let sid = "22222222-2222-4222-8222-222222222222";
    let transcript = project.join(format!("{sid}.jsonl"));
    let valid = format!(
        r#"{{"type":"user","uuid":"11111111-1111-4111-8111-111111111111","parentUuid":null,"sessionId":"{sid}","timestamp":"2026-08-14T01:00:00.000Z","message":{{"role":"user","content":"survivorneedle prompt"}}}}"#
    );
    let body = [
        "broken line one",
        "broken line two",
        "{\"type\":\"user\",\"message\":",
        "broken line four",
        "broken line five",
        valid.as_str(),
    ]
    .join("\n");
    std::fs::write(&transcript, format!("{body}\n")).expect("write transcript");

    let synced = sb.run(&[
        "--db",
        &db_s,
        "--robot",
        "sync",
        &transcript.to_string_lossy(),
    ]);
    assert!(
        synced.status.success(),
        "stdout={} stderr={}",
        stdout(&synced),
        stderr(&synced)
    );
    let out = sb.run(&["--db", &db_s, "search", "survivorneedle"]);
    assert!(out.status.success(), "stderr={}", stderr(&out));
    assert!(
        stdout(&out).contains("show msg_v1_11111111-1111-4111-8111-111111111111"),
        "{}",
        stdout(&out)
    );
}

#[test]
fn whitespace_only_transcript_is_an_empty_source_not_an_error() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("whitespace-only.db");
    let db_s = db.to_string_lossy().into_owned();

    let project = sb.home.join(".claude").join("projects").join("demo");
    std::fs::create_dir_all(&project).expect("create claude project root");
    let transcript = project.join("22222222-2222-4222-8222-222222222222.jsonl");
    std::fs::write(&transcript, "  \n\n\t\r\n   \n").expect("write transcript");
    let path = transcript.to_string_lossy().into_owned();

    for command in ["sync", "ingest"] {
        let out = sb.run(&["--db", &db_s, "--robot", command, &path]);
        assert!(
            out.status.success(),
            "{command}: stdout={} stderr={}",
            stdout(&out),
            stderr(&out)
        );
    }
}

#[test]
fn claude_queued_prompt_is_searchable_once_and_custom_title_names_the_session() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("claude-queue.db");
    let db_s = db.to_string_lossy().into_owned();

    let project = sb.home.join(".claude").join("projects").join("demo");
    std::fs::create_dir_all(&project).expect("create claude project root");
    let sid = "22222222-2222-4222-8222-222222222222";
    let user = |uuid: &str, parent: &str, second: u32, text: &str| {
        format!(
            r#"{{"type":"user","uuid":"{uuid}","parentUuid":{parent},"sessionId":"{sid}","timestamp":"2026-08-14T01:00:0{second}.000Z","cwd":"C:/dev/first-run","message":{{"role":"user","content":"{text}"}}}}"#
        )
    };
    let transcript = project.join(format!("{sid}.jsonl"));
    let body = [
        user("11111111-1111-4111-8111-111111111111", "null", 0, "first prompt"),
        format!(
            r#"{{"type":"queue-operation","operation":"enqueue","timestamp":"2026-08-14T01:00:01.000Z","sessionId":"{sid}","content":"queuedneedle typed mid turn"}}"#
        ),
        format!(
            r#"{{"type":"queue-operation","operation":"dequeue","timestamp":"2026-08-14T01:00:02.000Z","sessionId":"{sid}"}}"#
        ),
        format!(r#"{{"type":"custom-title","customTitle":"Named by the user","sessionId":"{sid}"}}"#),
        user(
            "33333333-3333-4333-8333-333333333333",
            r#""11111111-1111-4111-8111-111111111111""#,
            3,
            "second prompt",
        ),
    ]
    .join("\n");
    std::fs::write(&transcript, format!("{body}\n")).expect("write transcript");

    let synced = sb.run(&[
        "--db",
        &db_s,
        "--robot",
        "sync",
        &transcript.to_string_lossy(),
    ]);
    assert!(
        synced.status.success(),
        "stdout={} stderr={}",
        stdout(&synced),
        stderr(&synced)
    );

    let queued: i64 = rusqlite::Connection::open(&db)
        .expect("open db")
        .query_row(
            "SELECT COUNT(*) FROM catalog WHERE id LIKE 'msg_v1_queued-%'",
            [],
            |row| row.get(0),
        )
        .expect("count queued prompts");
    assert_eq!(queued, 1, "the queued prompt is one message");

    let out = sb.run(&["--db", &db_s, "search", "queuedneedle"]);
    assert!(out.status.success(), "stderr={}", stderr(&out));
    let text = stdout(&out);
    // The table cuts the title; the first prompt would show "first promp" instead.
    assert!(text.contains("Named by th"), "{text}");
    assert!(!text.contains("first promp"), "{text}");
}

#[test]
fn claude_tool_call_input_is_searchable_and_shown_in_full() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("claude-tool-input.db");
    let db_s = db.to_string_lossy().into_owned();

    let project = sb.home.join(".claude").join("projects").join("demo");
    std::fs::create_dir_all(&project).expect("create claude project root");
    let sid = "22222222-2222-4222-8222-222222222222";
    let call_uuid = "44444444-4444-4444-8444-444444444444";
    // Both strings are far past the 512 characters the one-line summary keeps.
    let command = format!("echo start {} endcommandneedle", "c".repeat(2500));
    let content = format!("fn main() {{}} // {} endfileneedle", "f".repeat(3000));
    let call = serde_json::json!({
        "type": "assistant",
        "uuid": call_uuid,
        "parentUuid": null,
        "sessionId": sid,
        "timestamp": "2026-08-14T01:00:00.000Z",
        "message": {"role": "assistant", "content": [
            {"type": "tool_use", "id": "toolu_1", "name": "Bash", "input": {"command": command}},
            {"type": "tool_use", "id": "toolu_2", "name": "Write", "input": {"file_path": "a.rs", "content": content}}
        ]}
    });
    let transcript = project.join(format!("{sid}.jsonl"));
    std::fs::write(&transcript, format!("{call}\n")).expect("write transcript");

    let synced = sb.run(&[
        "--db",
        &db_s,
        "--robot",
        "sync",
        &transcript.to_string_lossy(),
    ]);
    assert!(
        synced.status.success(),
        "stdout={} stderr={}",
        stdout(&synced),
        stderr(&synced)
    );

    for needle in ["endcommandneedle", "endfileneedle"] {
        let out = sb.run(&["--db", &db_s, "search", needle]);
        assert!(out.status.success(), "stderr={}", stderr(&out));
        assert!(
            stdout(&out).contains("msg_v1_"),
            "{needle}: {}",
            stdout(&out)
        );
    }
    let shown = sb.run(&["--db", &db_s, "show", &format!("msg_v1_{call_uuid}")]);
    assert!(shown.status.success(), "stderr={}", stderr(&shown));
    let text = stdout(&shown);
    assert!(text.contains("endcommandneedle"), "{text}");
    assert!(text.contains("endfileneedle"), "{text}");
}

#[test]
fn antigravity_thinking_tool_calls_and_system_errors_are_searchable() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("agy-fields.db");
    let db_s = db.to_string_lossy().into_owned();

    let id = "11111111-2222-4333-8444-555555555555";
    let logs = sb
        .home
        .join(".gemini")
        .join("antigravity-cli")
        .join("brain")
        .join(id)
        .join(".system_generated")
        .join("logs");
    std::fs::create_dir_all(&logs).expect("create antigravity logs dir");
    let steps = [
        r#"{"step_index":0,"source":"USER_EXPLICIT","type":"USER_INPUT","status":"DONE","created_at":"2026-08-14T01:00:00Z","content":"please build it"}"#,
        r#"{"step_index":1,"source":"MODEL","type":"PLANNER_RESPONSE","status":"DONE","created_at":"2026-08-14T01:00:01Z","content":"visibleanswerneedle","thinking":"hiddenreasoningneedle","tool_calls":[{"name":"run_command","args":{"CommandLine":"cargo build toolargneedle"}}]}"#,
        r#"{"step_index":2,"source":"SYSTEM","type":"ERROR_MESSAGE","status":"DONE","created_at":"2026-08-14T01:00:02Z","error":"quotaerrorneedle exceeded"}"#,
    ];
    let transcript = logs.join("transcript.jsonl");
    std::fs::write(&transcript, format!("{}\n", steps.join("\n"))).expect("write transcript");

    let synced = sb.run(&[
        "--db",
        &db_s,
        "--robot",
        "sync",
        &transcript.to_string_lossy(),
    ]);
    assert!(
        synced.status.success(),
        "stdout={} stderr={}",
        stdout(&synced),
        stderr(&synced)
    );

    for needle in [
        "visibleanswerneedle",
        "hiddenreasoningneedle",
        "toolargneedle",
    ] {
        let out = sb.run(&["--db", &db_s, "search", needle]);
        assert!(out.status.success(), "stderr={}", stderr(&out));
        assert!(
            stdout(&out).contains("msg_v1_"),
            "{needle}: {}",
            stdout(&out)
        );
    }
    // A system message is hidden unless asked for.
    let hidden = sb.run(&["--db", &db_s, "search", "quotaerrorneedle"]);
    assert!(
        !stdout(&hidden).contains("msg_v1_"),
        "system message leaked: {}",
        stdout(&hidden)
    );
    let shown = sb.run(&[
        "--db",
        &db_s,
        "search",
        "--include-system",
        "quotaerrorneedle",
    ]);
    assert!(shown.status.success(), "stderr={}", stderr(&shown));
    assert!(stdout(&shown).contains("msg_v1_"), "{}", stdout(&shown));
}

#[test]
fn antigravity_transcript_and_transcript_full_index_each_step_once() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("agy-dup.db");
    let db_s = db.to_string_lossy().into_owned();

    let id = "11111111-2222-4333-8444-555555555555";
    let logs = sb
        .home
        .join(".gemini")
        .join("antigravity-cli")
        .join("brain")
        .join(id)
        .join(".system_generated")
        .join("logs");
    std::fs::create_dir_all(&logs).expect("create antigravity logs dir");

    let step = |index: u64, source: &str, created: &str, content: &str, truncated: bool| {
        let marker = if truncated {
            ",\"truncated_fields\":[\"content\"]"
        } else {
            ""
        };
        format!(
            "{{\"step_index\":{index},\"source\":\"{source}\",\"type\":\"GENERIC\",\"status\":\"DONE\",\"created_at\":\"{created}\",\"content\":{}{marker}}}\n",
            serde_json::to_string(content).unwrap()
        )
    };
    // The short file keeps 2048 characters at each end of a long field around a marker line.
    let full_text = format!(
        "{} middleneedle {}{}",
        "a".repeat(2048),
        "m".repeat(6000),
        "z".repeat(2048)
    );
    let short_text = format!(
        "{}\n<truncated 6012 chars>\n{}",
        "a".repeat(2048),
        "z".repeat(2048)
    );
    let user = |content: &str| step(0, "USER_EXPLICIT", "2026-08-14T01:00:00Z", content, false);
    let short = format!(
        "{}{}{}",
        user("first prompt"),
        step(1, "MODEL", "2026-08-14T01:00:01Z", &short_text, true),
        step(2, "MODEL", "2026-08-14T01:00:02Z", "closing reply", false),
    );
    let full = format!(
        "{}{}{}",
        user("first prompt"),
        step(1, "MODEL", "2026-08-14T01:00:01Z", &full_text, false),
        step(2, "MODEL", "2026-08-14T01:00:02Z", "closing reply", false),
    );
    let short_path = logs.join("transcript.jsonl");
    let full_path = logs.join("transcript_full.jsonl");
    std::fs::write(&short_path, short).expect("write transcript");
    std::fs::write(&full_path, full).expect("write transcript_full");

    for path in [&short_path, &full_path] {
        let synced = sb.run(&["--db", &db_s, "--robot", "sync", &path.to_string_lossy()]);
        assert!(
            synced.status.success(),
            "stdout={} stderr={}",
            stdout(&synced),
            stderr(&synced)
        );
    }

    let conn = rusqlite::Connection::open(&db).expect("open db");
    let messages: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM catalog WHERE id LIKE 'msg_v1_%'",
            [],
            |row| row.get(0),
        )
        .expect("count messages");
    assert_eq!(messages, 3, "each step is one message, not one per file");
    let placements: i64 = conn
        .query_row("SELECT COUNT(*) FROM message_placements", [], |row| {
            row.get(0)
        })
        .expect("count placements");
    assert_eq!(placements, 6, "one placement per step in each file");
    drop(conn);

    // The text that only the untruncated file has is searchable.
    let out = sb.run(&["--db", &db_s, "search", "middleneedle"]);
    assert!(out.status.success(), "stderr={}", stderr(&out));
    assert!(stdout(&out).contains("msg_v1_"), "{}", stdout(&out));
}

fn antigravity_step(index: u64, source: &str, content: &str) -> String {
    format!(
        "{{\"step_index\":{index},\"source\":\"{source}\",\"type\":\"GENERIC\",\"status\":\"DONE\",\"created_at\":\"2026-08-14T01:00:0{index}Z\",\"content\":{}}}\n",
        serde_json::to_string(content).unwrap()
    )
}

/// Writes `stream` as numbered slices, the first cut inside a two-byte character and the second
/// inside a line, the way Antigravity cuts its transcript.
fn write_antigravity_chunks(dir: &std::path::Path, stream: &str) {
    std::fs::create_dir_all(dir).expect("create chunk dir");
    let bytes = stream.as_bytes();
    let first = bytes.iter().position(|&byte| byte >= 0x80).unwrap() + 1;
    let second = first + 50;
    for (number, slice) in [&bytes[..first], &bytes[first..second], &bytes[second..]]
        .into_iter()
        .enumerate()
    {
        std::fs::write(dir.join(format!("{number:08}.jsonl")), slice).expect("write chunk");
    }
}

fn antigravity_logs(sb: &Sandbox, id: &str) -> PathBuf {
    let logs = sb
        .home
        .join(".gemini")
        .join("antigravity-cli")
        .join("brain")
        .join(id)
        .join(".system_generated")
        .join("logs");
    std::fs::create_dir_all(&logs).expect("create antigravity logs dir");
    logs
}

fn count(db: &std::path::Path, sql: &str) -> i64 {
    rusqlite::Connection::open(db)
        .expect("open db")
        .query_row(sql, [], |row| row.get(0))
        .expect("count rows")
}

#[test]
fn antigravity_session_with_only_chunk_files_is_indexed_completely() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("agy-chunks.db");
    let db_s = db.to_string_lossy().into_owned();
    let logs = antigravity_logs(&sb, "11111111-2222-4333-8444-555555555555");
    let stream = format!(
        "{}{}{}",
        antigravity_step(0, "USER_EXPLICIT", "caf\u{e9} firstneedle prompt"),
        antigravity_step(1, "MODEL", "middle reply with secondneedle inside"),
        antigravity_step(2, "MODEL", "closing thirdneedle reply"),
    );
    write_antigravity_chunks(&logs.join("chunks").join("transcript"), &stream);

    let synced = sb.run(&["--db", &db_s, "--robot", "sync", "--discover"]);
    assert!(
        synced.status.success(),
        "stdout={} stderr={}",
        stdout(&synced),
        stderr(&synced)
    );

    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM catalog WHERE id LIKE 'msg_v1_%'"),
        3,
        "every step must survive the cuts"
    );
    for needle in ["firstneedle", "secondneedle", "thirdneedle"] {
        let out = sb.run(&["--db", &db_s, "search", needle]);
        assert!(out.status.success(), "stderr={}", stderr(&out));
        assert!(
            stdout(&out).contains("msg_v1_"),
            "{needle}: {}",
            stdout(&out)
        );
    }
}

#[test]
fn antigravity_chunks_next_to_the_main_files_add_no_messages() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("agy-both.db");
    let db_s = db.to_string_lossy().into_owned();
    let logs = antigravity_logs(&sb, "11111111-2222-4333-8444-555555555555");
    let stream = format!(
        "{}{}{}",
        antigravity_step(0, "USER_EXPLICIT", "caf\u{e9} first prompt"),
        antigravity_step(1, "MODEL", "middle reply"),
        antigravity_step(2, "MODEL", "closing reply"),
    );
    std::fs::write(logs.join("transcript.jsonl"), &stream).expect("write transcript");
    std::fs::write(logs.join("transcript_full.jsonl"), &stream).expect("write transcript_full");
    write_antigravity_chunks(&logs.join("chunks").join("transcript"), &stream);
    write_antigravity_chunks(&logs.join("chunks").join("transcript_full"), &stream);

    let synced = sb.run(&["--db", &db_s, "--robot", "sync", "--discover"]);
    assert!(
        synced.status.success(),
        "stdout={} stderr={}",
        stdout(&synced),
        stderr(&synced)
    );

    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM catalog WHERE id LIKE 'msg_v1_%'"),
        3,
        "four copies of a step are one message"
    );
    // The four sources hold the same bytes, so they are one document.
    assert_eq!(count(&db, "SELECT COUNT(*) FROM message_placements"), 3);
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(DISTINCT session_id) FROM message_placements"
        ),
        1,
        "chunk directories must join the session of the transcript files beside them"
    );
    assert_eq!(count(&db, "SELECT COUNT(*) FROM source_scans"), 4);
}

#[test]
fn sync_skips_an_oversized_record_and_indexes_the_records_around_it() {
    let sb = Sandbox::new();
    let db = sb.dir.path().join("oversized.db");
    let db_s = db.to_string_lossy().into_owned();

    let project = sb.home.join(".claude").join("projects").join("demo");
    std::fs::create_dir_all(&project).expect("create claude project root");
    let record = |uuid: &str, text: &str| {
        format!(
            r#"{{"type":"user","uuid":"{uuid}","parentUuid":null,"sessionId":"22222222-2222-4222-8222-222222222222","timestamp":"2026-08-14T01:00:00.000Z","cwd":"C:/dev/first-run","message":{{"role":"user","content":"{text}"}}}}"#
        )
    };
    // One record just over the record limit, between two normal ones.
    let huge = "a".repeat(agent_session_grep_ports::STREAM_RECORD_MAX_BYTES as usize + 1024);
    let body = format!(
        "{}\n{}\n{}\n",
        record("11111111-1111-4111-8111-111111111111", "beforeneedle"),
        record("33333333-3333-4333-8333-333333333333", &huge),
        record("44444444-4444-4444-8444-444444444444", "afterneedle"),
    );
    let fixture = project.join("s1.jsonl");
    std::fs::write(&fixture, body).expect("write claude fixture");
    let fixture_s = fixture.to_string_lossy().into_owned();

    let synced = sb.run(&["--db", &db_s, "--robot", "sync", &fixture_s]);
    assert!(
        synced.status.success(),
        "stdout={} stderr={}",
        stdout(&synced),
        stderr(&synced)
    );
    let frame = first_frame(&synced);
    assert_eq!(frame["data"]["emitted"], 2, "{frame}");
    assert_eq!(frame["data"]["skipped"], 1, "{frame}");
    let warnings = frame["warnings"].to_string();
    assert!(warnings.contains("line 2: record of"), "{frame}");

    for needle in ["beforeneedle", "afterneedle"] {
        let out = sb.run(&["--db", &db_s, "search", needle]);
        assert!(out.status.success(), "stderr={}", stderr(&out));
        assert!(
            stdout(&out).contains("msg_v1_"),
            "{needle}: {}",
            stdout(&out)
        );
    }
}
