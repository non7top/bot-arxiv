# ADR-0011: Session list and transcript browser

> Governance record
>
> - decision_id: ADR-0011
> - title: Session list and transcript browser
> - status: **Accepted (2026-12-24)**
> - owner: repository owner
> - evidence_path: `crates/agent-session-grep-adapters-sqlite/src/lib.rs` (`session_activity`, schema v20);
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

## Not done yet

Find within a conversation, collapsible tool calls, and indicators for skipped lines, truncated fields and dropped duplicate sources.
