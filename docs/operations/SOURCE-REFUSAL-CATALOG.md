# Source refusal catalog

Principle: a source is refused only when it is damaged so badly that no text can be
recovered from it, or when it is not a transcript of any known provider. Everything
else is indexed as far as it can be read, and what was left out is reported as a
diagnostic. A refusal of one source never stops a run over many sources.

"Unreadable" therefore means exactly one of:

- U1: the file cannot be opened or read (permissions, I/O error).
- U2: no provider recognizes the content, and no line or row parses as a record of any
  provider (random bytes, a text file, a different JSON document).
- U3: the file is a transcript of a known provider but yields zero recoverable
  messages after every salvage step below.

Every other case in this catalog is a defect: the file has recoverable text and is
currently refused. Status values: `open`, `fixed (PR)`, `kept` (refusal is correct).

Evidence column: `code` means read from the source at the cited place, `repro` means
reproduced on a real or synthetic file. A case moves to `fixed` only together with a
test that fails before the change and passes after it.

## Whole-source refusals that have recoverable text

| ID | Case | Where | Today | Target | Status |
|----|------|-------|-------|--------|--------|
| R1 | Invalid UTF-8 anywhere in the probe sample (first 64 non-blank lines) of a line-oriented provider | `probe` in claude, codex, antigravity, codebuddy, grok, kimi, openclaw, pi, qoder, aider | probe fails, source reported as "no provider recognized" | decode lossily (U+FFFD) per line for probing | fixed (issue 3; also cline and hermes) |
| R2 | Invalid UTF-8 inside one record while parsing | `parse_source` of the same providers (claude `lib.rs` line ~914) | `StructuralFatal`, whole file rolled back | decode that record lossily, keep the text around the bad bytes, add a diagnostic | fixed (issue 3) |
| R3 | One record larger than the record cap (128 MiB; was 8 MiB, raised because the largest local Claude line was 7.4 MiB) | `read_one_bounded_line` in `crates/agent-session-grep-ports/src/lib.rs`, used by the probe sample and by parse | `RecordTooLarge` aborts the whole file | skip that record up to the next newline, add a diagnostic, continue | fixed (issue 4) |
| R4 | Too many broken lines in the probe sample (more than the tolerance) | claude `probe` (`SAMPLE_BROKEN_TOLERANCE`); codex has a similar "sampled lines parsed" refusal, other providers to confirm | whole source refused although other lines parse | refuse only when no sampled line parses as a provider record | fixed (issue 5; claude and codex were the only providers with the rule) |
| R5 | Whitespace-only file | `probe` ("empty input: no non-blank lines") | refused | treat as an empty source, no error | fixed (issue 5; `ReadOnlySource::is_blank`, handled like a 0-byte source) |
| R6 | Single-document JSON larger than the JSON cap (32 MiB) | `JSON_FAMILY_MAX_SOURCE_BYTES`, `read_bounded_source` (cline array, hermes session JSON) | `SourceTooLarge` | raise the cap or stream the array | fixed (issue 6; cline and hermes read the array one element at a time, no total size cap, one element is bounded by the 128 MiB record cap; aider Markdown and the hermes `state.db` keep the 32 MiB cap) |
| R7 | Truncated or partly damaged single-document JSON (crash during write) | cline `parse` ("not valid JSON"), hermes `parse` | whole file refused | salvage the complete leading elements, diagnostic for the rest | fixed (issue 6; a damaged document counts as one skipped record, so the source is marked incomplete; a document with no complete element is still refused) |
| R8 | SQLite database larger than the old 128 MiB cap | `SQLITE_MAX_SOURCE_BYTES`, `sqlite_snapshot` in `crates/agent-session-grep-adapters-sqlite/src/source_fs.rs` | `source_io`; one 199 MiB OpenCode database aborted `sync --discover` | raise or remove the cap; keep the snapshot off RAM-backed temp space | fixed (issue 7): the cap is 1 GiB; snapshot and provider temp copies go to `TMPDIR` if set, else disk-backed `/var/tmp` where writable (`sqlite_scratch_dir`); the Hermes variant keeps its 32 MiB whole-source ceiling |
| R9 | One bad row in a SQLite source (opencode: message with unknown session, empty session id; hermes: duplicate session ids, inconsistent ownership; cursor: unparsable record) | `provider-opencode`, `crates/agent-session-grep-provider-hermes/src/sqlite_state.rs`, `provider-cursor` | `StructuralFatal`, whole database refused | skip the row, diagnostic, index the rest | open (error sites seen, row-level behavior to confirm per provider) |
| R10 | Message-count ceiling in SQLite providers ("too many ... messages") | opencode, hermes, cursor | whole database refused | raise or remove; if a ceiling stays, index up to it and report the rest | open (code) |
| R11 | Any skipped line marks the session's relations incomplete, so `context` and the web UI fail for the whole session with `schema_incompatible` | `relation_complete: staged.report.skipped == 0` in `crates/agent-session-grep-cli/src/lib.rs`, error in `crates/agent-session-grep-adapters-sqlite/src/lib.rs` | session unusable in `context` | build the context from the parts that exist, with a warning | open (code, repro for the noise case) |
| R12 | Claude injected noise lines counted as skipped (special case of R11) | `provider-claude` noise filter | `context` fails | not counted | fixed (PR 2 in the fork) |
| R13 | A discovered source that fails aborts the whole `sync --discover` run | `sync_files_inner` | run exits with an error, nothing after the bad source is indexed | skip the source, diagnostic, continue | fixed (PR 1 in the fork) |

## Antigravity storage model (one logical transcript, several physical files)

Per session `brain/<id>/.system_generated/logs/` holds `transcript.jsonl` (large fields
truncated, marked by `truncated_fields`), `transcript_full.jsonl` (untruncated), and
`chunks/transcript/` and `chunks/transcript_full/` with 102400-byte pieces of the same
bytes. A native SQLite store `conversations/<id>.db` (table `steps`, protobuf blobs) also
exists and is not read at all. The layout may change, for example to chunks only.

| ID | Case | Today | Target | Status |
|----|------|-------|--------|--------|
| R14 | `transcript.jsonl` and `transcript_full.jsonl` of one session are indexed as two sources | repro: one session with about 188 messages gave 380 catalog entries and 376 placements, so every message is stored twice | read every source of a session; `transcript_full` is the reference; entries from any other source are compared with the reference entry of the same step index and dropped when they duplicate it (see the duplicate rule below) | fixed (issue 10) |
| R15 | Chunk-only sessions (main file absent) | chunk files are individually unparsable, so such a session yields nothing, or nothing useful after a blanket skip | always reassemble chunks in numeric order into one stream and read it like any other source; it becomes the reference when `transcript_full` is absent | fixed (issue 11): each chunk directory is one source; a gap in the numbering ends the line so records on either side never fuse |

Antigravity stores that discovery does not read at all (the registered root is
`.gemini/antigravity-cli`, `*.jsonl`, in `PROVIDER_DISCOVERY_ROOTS`; only the transcripts and `history.jsonl` are
read):

| Store | What it holds (checked on one machine) | Use |
|-------|----------------------------------------|-----|
| `conversations/<id>.db` | one SQLite file per conversation (127 files, same count as the brain sessions); table `steps` with protobuf blobs, 314 rows for the sample session whose `transcript.jsonl` has 314 lines | native source and fallback if the exported logs disappear; needs a protobuf decoder |
| `conversation_summaries.db` | table `conversation_summaries` (127 rows: title, preview, step count, last modified time, workspace), plus Antigravity's own FTS5 index in `conversations_fts` | session titles and workspace, which the transcript files lack |
| `history.jsonl` | 2002 lines, one per user prompt: display text, timestamp, workspace, conversation id, optional type such as `slash_command` | workspace per conversation, and prompts that survive if the logs are lost |
| `brain/<id>/.system_generated/steps/<n>/output.txt`, `messages/*.json`, `tasks/*.log` | tool outputs, inter-agent messages, task logs | one session, probe = first 60 characters of the first long line, searched in `transcript_full.jsonl`: step outputs 97 of 97 testable present, task logs 11 of 12, messages 9 of 18. Outputs and task logs are covered by the transcript; about half of the message files are not, so they may hold unique text. Weak test, one session. |

| ID | Case | Target | Status |
|----|------|--------|--------|
| R16 | The stores above are not indexed | Read each of them. One session identity (the conversation id) joins them. Facts are deduplicated by (conversation id, step index) for steps, and by (conversation id, timestamp, text) for prompts. Reference order for a step: `transcript_full`, then `transcript`, then reassembled chunks, then the native database. Metadata (title, workspace) comes from the summaries database and `history.jsonl`. | partly fixed (issue 12): the session title comes from the summaries database and the workspace from `history.jsonl`; the slash commands, shell commands and conversation-less prompts of `history.jsonl` are indexed (ADR-0012); `messages/*.json` is measured and left out (3714 of 3715 texts are in the transcripts; the 385 other files are binary); the native databases are not decoded yet (ADR-0012 has the join key, counts and the reasons) |

Native database, what is known and what is open (counts from one machine, no content looked at):
147 conversation databases hold 110,932 rows in `steps`. The columns are `idx`, `step_type`,
`status`, `has_subtrajectory`, `metadata`, `error_details`, `permissions`, `task_details`,
`render_info`, `step_payload` (blobs) and `step_format`. Other tables are `gen_metadata`,
`executor_metadata`, `trajectory_meta` and `trajectory_metadata_blob`. No `.proto` schema is
available, so decoding means either walking the protobuf wire format without a schema and keeping
the string fields, or waiting for a documented format. That decision, and how `step_type` maps to
the roles of the exported logs, needs its own design note before code.

Duplicate rule: no source is skipped because another one probably covers it. Every
source is read. An entry counts as a duplicate of the reference entry (same session, same
step index) when its content hash is equal, or when it is a truncated form of it. A
truncated field is not a prefix: it is the first 2048 characters, a marker line
(`<truncated N ...>`), then the last 2048 characters, so the comparison uses the step index,
role, timestamp and the two ends of the text (implemented in issue 10 as a conversation
scoped message id; the store keeps the longer text). Duplicates are dropped. An entry that
differs from the reference, or has no reference entry, is kept and labelled with its
source, so differences such as the in-place mismatch described under K7 stay visible. Reads are not avoided; they are made cheap by
streaming, per-entry hashing and appending only new bytes of a growing file.

## Correct refusals and non-refusals

| ID | Case | Why it stays |
|----|------|--------------|
| K1 | Source cannot be opened or read (U1) | Nothing to index. Reported per source and skipped in discovery; explicit `sync <file>` still fails. |
| K2 | No provider recognizes the content (U2) | Not a transcript. Reported per source. |
| K3 | Two providers match with equal confidence | Guessing could attach a source to the wrong provider. Discovery resolves it from the path; an explicit sync reports it. |
| K4 | SQLite file lacks the provider's tables | Not that provider's database (U2). |
| K5 | Sink or serialization errors inside a provider (`emit` failures) | Internal errors, not data problems. |
| K6 | Source changed while being read | Already deferred to the next run instead of failing. |
| K7 | Antigravity `logs/chunks/**` slices | Each chunk is a 102400-byte piece of `transcript.jsonl` or `transcript_full.jsonl`, cut through lines and characters. Checked on one machine (127 sessions): in 110 of the 112 sessions that have chunks, the chunks joined in order are byte-identical to the main file; in the other 2 they cover only the later part (they start at a later step), and in 3 of those 4 files that part is an exact tail of the main file. In 1 file (`transcript`, one session) the chunks differ in place from the main file in 8611 bytes. Skipping was therefore not lossless in every case, and would have lost everything if Antigravity stopped writing the main files; the chunks are now read as one stream per directory (R15), and their steps merge with the main files by the step id of R14. |

## Working order

1. R1, R2, R3, R4, R5 in the shared line reader and in each provider, so one change in
   `ports` covers every line-oriented provider.
2. R8, R10, R9 for SQLite sources.
3. R6, R7 for single-document JSON.
4. R11 so that a damaged line never disables `context`.
