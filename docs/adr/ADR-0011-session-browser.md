# ADR-0011: Session list and transcript browser

> Governance record
>
> - decision_id: ADR-0011
> - title: Session list and transcript browser
> - status: **Accepted (2026-12-24)**
> - owner: repository owner
> - evidence_path: `crates/agent-session-grep-adapters-sqlite/src/lib.rs` (`session_activity`, schema v20; `source_scans` facts, schema v22);
>   `crates/agent-session-grep-cli/src/serve.rs` (`/api/sessions`);
>   `crates/agent-session-grep-cli/tests/first_run_closure.rs`

## Context

Search answers "where was this said". It does not answer "what did I work on last week" or "show me that whole conversation". Users and GUI integrations need a list of sessions with enough facts to pick one (provider, title, repository, working directory, first and last timestamp, message count) and a way to read a session as one conversation.

## Decision

- A `session_activity` table (schema v20) holds one row per Session: provider, first and last message timestamp, a sortable key for the last timestamp, and the distinct message count. It is derived from the catalog in the same batch as `session_titles`, rebuilt by `index rebuild`, and backfilled by the migration. A missing row means unknown: the session is listed last with null facts and never matches a time or provider filter.
- The facts that already have projections are not copied: title comes from `session_titles`, repository from `session_repo_slugs`, working directory from the resume claims.
- `sessions` (CLI and robot) and `AppRequest::SessionSummaries` list sessions by last activity, newest first, with the same filters as search (`--provider`, `--repo`, `--since`, `--until`) and the usual cursor and budget flags.
- `GET /api/sessions` forwards the same parameters (`limit`, `max_bytes`, `cursor`, repeated `provider`, `since`, `until`, `repo`). Unknown, duplicate or empty parameters are refused like on `/api/search`.
- The web UI gets a `Sessions` button that fills the sidebar with this list using the current filters. Opening a card shows the whole conversation through the existing `/api/context` view. Opening a search hit scrolls to and marks the matching message. Message headers show their timestamps.
- The UI stays loopback-only, bearer-token protected and free of external requests; the embedded-UI tests pin that.
- What a conversation's source files left out is stored per source and shown as source notes (schema v22). `source_scans` gains nullable `skipped_records` and `truncated_fields`, written right after the batch that carries the source is committed; every commit of a source resets them to NULL first, so a crash between the two leaves the facts unknown, never stale. NULL means unknown: rows scanned before v22 stay NULL until the source changes (no forced re-parse of existing indexes), and the notes say how many source files are not recorded instead of counting them as zero.
- `skipped_records` is the parser's skipped count (bad JSON, records over the size limit, unread rows). `truncated_fields` counts records in which the provider's own export listed cut fields; only the Antigravity adapter reports it, because it is the only format that marks this. Duplicate source files are derived, not stored: files of one session that claim the same document (same bytes, so one set of placements).
- `context` (CLI, robot and `GET /api/context`) returns `source_notes`: `sources`, `recorded`, `skipped_records`, `truncated_fields`, `duplicate_sources` and `partial_sources` (source files without a complete relation scan, which also covers unrecorded files). Counts are summed over the session's source files; a file shared with other sessions counts in full for each. No paths are returned.
- The conversation view shows one chip per non-zero count and a muted chip for unrecorded files.

## Not done yet

Collapsing tool calls by kind (long messages collapse by size), and a design note with screenshots of the list and conversation views.
