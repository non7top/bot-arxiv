# ADR-0012: Antigravity prompt history and the other native stores

> Governance record
>
> - decision_id: ADR-0012
> - title: Antigravity prompt history and the other native stores
> - status: **Accepted (2026-12-25)**
> - owner: repository owner
> - evidence_path: `crates/agent-session-grep-provider-antigravity/src/lib.rs` (`HISTORY_VARIANT_ID`);
>   `crates/agent-session-grep-application/src/relocation.rs` (`is_antigravity_prompt_history`);
>   `crates/agent-session-grep-cli/tests/first_run_closure.rs`

## Context

Issue 12: besides `brain/<id>/.system_generated/logs/transcript*.jsonl`, an Antigravity install holds other stores that discovery did not read. Counts below are from one machine, no content looked at.

- `history.jsonl`: 2046 lines (`display`, `timestamp` in Unix milliseconds, `workspace`, `conversationId`, optional `type` of `slash_command` or `shell`). 41 lines have no `conversationId`. Of the lines with one, 122 prompt texts (105 slash commands, 4 shell, 13 plain) are not found in the transcripts; the other 1883 are.
- `brain/<id>/.system_generated/messages/*.json`: 4224 files, one JSON document each (`sender`, `recipient`, `content` or `stepPayload`, `timestamp`).
- `conversations/<id>.db`: table `steps` with protobuf blobs.
- `conversation_summaries.db`: titles and workspace, already read by the sidecar (issue 12, first part).

## Decision

1. Facts are deduplicated by their natural key: a step by (conversation id, step index), a prompt by (conversation id, timestamp, text). A store never re-indexes what a transcript already holds.
2. `history.jsonl` becomes the additive variant `antigravity/history-jsonl-v1`. It indexes only the lines a transcript cannot hold: `slash_command` and `shell` lines, and lines without a conversation. Plain prompts of a conversation are counted in a diagnostic and skipped, so no prompt is stored twice and no cross-file read is needed at parse time. This is a deterministic rule on the line itself.
3. Message identity is `antigravity:<conversation id or ->:prompt-<timestamp ms>-<16 hex of the text hash>`, so a line seen twice, or again after the file grows, is one message. The role is `user`; the timestamp is the line's, converted to UTC.
4. Sessions: a prompt joins a per-workspace history session (`prompt-history:<workspace>`), not the conversation's own session. The conversation's session id is scoped by the namespace of its transcript's directory, which a source outside `brain/` does not know; guessing it would risk a second session id for one conversation. The conversation id stays in the message id. The variant adds no resume claim, so a history session is never resumable and cannot conflict with a transcript's claim.
5. Installation: `antigravity-cli/history.jsonl` is its own installation root (the file). With the parent directory as root, the history source would own every transcript below it. The default discovery root becomes `.gemini/antigravity-cli` (extension `jsonl`); registered single-file roots are not walked.
6. `enrich_staged` (title, workspace, per-conversation message ids) skips this variant.

## `brain/<id>/.system_generated/messages/*.json`: not indexed

Measured on one machine (read-only, counts only). 4224 files. 3715 carry a text `content`: 3714 of them start with text found in the transcripts of their own conversation (first 60 characters, the weak test of issue 12 but over every file instead of one session), and the one that does not is 132 bytes. 385 carry only `stepPayload`: all are base64 strings (676 to 17316 characters), not text, and none of their long substrings occur in a transcript. 128 files hold neither. The earlier "9 of 18" came from one session and does not hold across the store.

Decision: no source and no variant. The text is already indexed through the transcripts, and the 385 payloads are binary like the native `steps` blobs below; they are decoded together with them, if ever.

## Native `conversations/<id>.db`: design note, decoding deferred

Facts (151 databases, read on private copies, counts only):

- Tables `steps`, `trajectory_meta`, `gen_metadata`, `executor_metadata`, `parent_references`, `trajectory_metadata_blob`, `battle_mode_infos`. `steps` columns: `idx`, `step_type`, `status`, `has_subtrajectory`, `metadata`, `error_details`, `permissions`, `task_details`, `render_info`, `step_payload` (blob), `step_format`.
- Joined to transcripts by (conversation id, step index = `idx`): 109426 steps are in both, 0 are only in a transcript, 2743 (2.4 percent, in 39 of the 151 conversations) are only in the database. Brain directories and databases pair one to one (151 and 151).
- `step_payload` is protobuf. No schema is published, and `step_type` is an undocumented integer enum (the database-only steps spread over 8 or more values, led by 15, 132, 5, 8, 21).

Decision: not decoded in this change.

- A schema-less decoder would label nothing, so which string field is the user-visible text would be a guess. An index built on a guess is worse than a gap that is named.
- Every transcript step exists in the database and the reverse is nearly true, so the database holds no history the transcripts lack except those 2743 steps. Whether they carry text is unknown until a decoder exists.
- Trigger to revisit: a conversation whose database exists and whose transcripts do not (0 of 151 now), or a user need for the 2743 steps. The join key and the dedupe rule (conversation id, step index) are already fixed by decision 1, so a later source adds only steps the transcripts lack.

Until then issue 12 stays open for this part.

## Consequences

- Slash commands, shell commands and prompts typed outside any conversation become searchable. A deleted `history.jsonl` keeps its indexed prompts like any other deleted source (they are removed only with `--prune`).
- Discovery now walks `antigravity-cli/` instead of `antigravity-cli/brain/`. The only other `.jsonl` file outside `brain/` on the checked machine is `history.jsonl`.
