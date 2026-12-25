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

## Not decided here

- `messages/*.json` and the native `steps` databases are separate sources with their own design: the first needs a per-file source model, the second a protobuf decoder note. They follow in their own changes, each with fixtures and tests. Until then issue 12 stays open.

## Consequences

- Slash commands, shell commands and prompts typed outside any conversation become searchable. A deleted `history.jsonl` keeps its indexed prompts like any other deleted source (they are removed only with `--prune`).
- Discovery now walks `antigravity-cli/` instead of `antigravity-cli/brain/`. The only other `.jsonl` file outside `brain/` on the checked machine is `history.jsonl`.
