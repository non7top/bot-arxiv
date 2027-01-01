# Changelog

All notable changes to agent-session-grep are documented here. The format is
based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.0](https://github.com/non7top/bot-arxiv/compare/v0.3.0...v0.4.0) (2027-01-01)


### Features

* **web:** show what a conversation's source files left out ([d2bf5a4](https://github.com/non7top/bot-arxiv/commit/d2bf5a48a230b5a06b5b86e178f655c87b377012))
* **web:** show what a conversation's source files left out (skipped records, cut fields, duplicate sources) ([045e6ae](https://github.com/non7top/bot-arxiv/commit/045e6ae573957c2b65f80db31b6ab5ee9a5c432f))


### Bug Fixes

* **json:** stream cline and hermes JSON documents and keep the complete elements of a damaged one ([407820b](https://github.com/non7top/bot-arxiv/commit/407820b0e9d76fd9df9cd6cc4576c5e83182d74a))
* **json:** stream cline and hermes JSON documents and keep the complete elements of a damaged one ([ca9c424](https://github.com/non7top/bot-arxiv/commit/ca9c42490aee88054df2958dc92540ce3920393b))
* **release:** put the binary in bin/ inside the release archive ([65618db](https://github.com/non7top/bot-arxiv/commit/65618db1f3a13bcab5882a82f82899df3f26f068))
* **release:** put the binary in bin/ inside the release archive ([eb84f30](https://github.com/non7top/bot-arxiv/commit/eb84f309760486d8604a7c30ddb89a5e1b0dcc86))
* **sqlite:** index databases above 128 MiB and keep their temp copies off RAM-backed temp space ([a0976b6](https://github.com/non7top/bot-arxiv/commit/a0976b6c2e352288cec09e8375b4560fc0dbdfbb))
* **sqlite:** index databases above 128 MiB and keep their temp copies off RAM-backed temp space ([fd8b16d](https://github.com/non7top/bot-arxiv/commit/fd8b16df20539e9c4f67fd2c06283d301dc40288))
* **sqlite:** skip a bad opencode or hermes row instead of refusing the database ([598f22d](https://github.com/non7top/bot-arxiv/commit/598f22db4f6737e6e8732c3b25f8f268e8254cea))
* **sqlite:** skip a bad opencode or hermes row instead of refusing the database ([66ab70d](https://github.com/non7top/bot-arxiv/commit/66ab70d1989b12dfaece38a0ebfdd29351a63779))


### Performance Improvements

* **sqlite:** skip unchanged fts rows and scope the session and alias rebuilds to the batch ([40c7a67](https://github.com/non7top/bot-arxiv/commit/40c7a67746c29feb1a580a1635422bbe5bf1143e))
* **sqlite:** skip unchanged fts rows and scope the session and alias rebuilds to the batch ([45182c3](https://github.com/non7top/bot-arxiv/commit/45182c35e967002049402d5e094657bc7a88e523))
* **sqlite:** stop storing a second copy of the message text in the FTS table ([6c03c16](https://github.com/non7top/bot-arxiv/commit/6c03c168248807ce239b11dbe13b20a17ec09e9b))
* **sqlite:** stop storing a second copy of the message text in the FTS table ([e58cf44](https://github.com/non7top/bot-arxiv/commit/e58cf44c33bb8b6262c98e5ff123b97dc07d8196))

## [0.3.0](https://github.com/non7top/bot-arxiv/compare/v0.2.0...v0.3.0) (2026-12-25)


### Features

* **antigravity:** index prompts from history.jsonl that no transcript holds ([72ca229](https://github.com/non7top/bot-arxiv/commit/72ca229726d3c3f66dfdd5a9bf7b890e9e5ed0a9))
* **antigravity:** index slash commands, shell commands and conversation-less prompts from history.jsonl ([1b04c40](https://github.com/non7top/bot-arxiv/commit/1b04c40033da785280b4c80aced75750dec69d99))
* **web:** find in a conversation, collapsible long messages, links to a message ([8829277](https://github.com/non7top/bot-arxiv/commit/8829277b6b24a32f85c1556d39768cbdccb0cf5b))
* **web:** find in a conversation, collapsible long messages, links to a message ([9e70f86](https://github.com/non7top/bot-arxiv/commit/9e70f864400edf16d780bff0a88ffb1325566fdb))

## [0.2.0](https://github.com/non7top/bot-arxiv/compare/v0.1.0...v0.2.0) (2026-12-25)


### Features

* **antigravity:** use the summaries database title as the session title ([982618e](https://github.com/non7top/bot-arxiv/commit/982618e94a55fe3e1a0c5fabafd0fa87e48348a7))
* **sessions:** list sessions by last activity with provider, title, repo, working directory and timestamps ([23c51ef](https://github.com/non7top/bot-arxiv/commit/23c51efc045f44768b394ad2e400490ac04a7f57))
* **sessions:** list sessions by last activity with provider, title, repo, working directory and timestamps ([53b58e6](https://github.com/non7top/bot-arxiv/commit/53b58e643a15d101d4ac9036d229473607accc0a))
* **web:** browse sessions by last activity and jump from a search hit to its message ([90ce291](https://github.com/non7top/bot-arxiv/commit/90ce291665f1bec5c1de30e08bc80f3095518fcd))
* **web:** browse sessions by last activity and jump from a search hit to its message ([8912084](https://github.com/non7top/bot-arxiv/commit/891208448612c60b775dc87577603f855422c5f2))


### Bug Fixes

* **docs:** add the governance record to the session browser ADR ([247f5f0](https://github.com/non7top/bot-arxiv/commit/247f5f0616321ffc716c4111d8e655b9c7fa0a1f))
* **probe:** refuse a source only when no sampled line parses and treat whitespace-only files as empty ([a8d6a40](https://github.com/non7top/bot-arxiv/commit/a8d6a406843f2e32091c7aeba88bb0c1bf8b2761))
* **probe:** refuse a source only when no sampled line parses and treat whitespace-only files as empty ([7f2e67c](https://github.com/non7top/bot-arxiv/commit/7f2e67c7bd0cc3a63abccbbbbcc2bee594366ba0))
* **release:** find the release tag from the release assets instead of the workflow run commit ([73dc5c2](https://github.com/non7top/bot-arxiv/commit/73dc5c2000a0e07b49f511b644a63fb288c570e5))
* **release:** find the release tag from the release assets instead of the workflow run commit ([c2d4b88](https://github.com/non7top/bot-arxiv/commit/c2d4b88ea831ac827c0e83f2cb93d0c2062c8422))
* **release:** match Cargo.lock packages by the parsed name value so release PRs bump the lock file ([9fe4236](https://github.com/non7top/bot-arxiv/commit/9fe423669c2bb327b5d9ccf027dfef36fca37f88))
* **release:** match Cargo.lock packages by the parsed name value so release PRs bump the lock file ([5df3b59](https://github.com/non7top/bot-arxiv/commit/5df3b5974cf70924a8d9d5fda8b807b535e89452))
* **release:** stop tests and README from pinning the released version number ([2bfad80](https://github.com/non7top/bot-arxiv/commit/2bfad80b0d473764fe29db5fa17b8cefa0a426fd))
* **release:** stop tests and README from pinning the released version number ([28f7eb8](https://github.com/non7top/bot-arxiv/commit/28f7eb84730f2d2dfe1a2054cbd5747251513331))

## 0.1.0 (2026-12-25)


### Features

* **adapters-sqlite:** search session metadata without indexing source paths ([1748a63](https://github.com/non7top/bot-arxiv/commit/1748a6304182e905437123a384667bfe46040ba0))
* **adapters-sqlite:** stream source capture/verify without whole-file buffers ([220d165](https://github.com/non7top/bot-arxiv/commit/220d16598bd019992db7d7caceb890c30e654acc))
* **adapters:** persist tool activities and filter search by facets (schema v12) ([f826cb5](https://github.com/non7top/bot-arxiv/commit/f826cb54b7ec71bc5484b592525eae2d2fbba25c))
* **application:** add source-scoped stage and provider selection ([e73bf87](https://github.com/non7top/bot-arxiv/commit/e73bf872e9814976b844314466d58078431402aa))
* **application:** rank lexical hits by recency decay and sidechain penalty ([c29ecda](https://github.com/non7top/bot-arxiv/commit/c29ecda46445d18731ba0288f3f02814931f787e))
* **application:** show match-centered search snippets ([d556216](https://github.com/non7top/bot-arxiv/commit/d556216587a28970ca3f5aa5e34d8b57ab378b4d))
* **cjk:** index unigram tokens so single-character queries recall ([b515f88](https://github.com/non7top/bot-arxiv/commit/b515f88ee0b4d0faa7e901e9a052fc7732313c88))
* **cli:** add headless TUI snapshot and loopback serve projection ([89d5081](https://github.com/non7top/bot-arxiv/commit/89d508186d62dbbe125e5b08a037687b9c414337))
* **cli:** close the first-run loop with default store path and fail-closed reads (B3) ([d5b2d54](https://github.com/non7top/bot-arxiv/commit/d5b2d54e65456fa3c5b938d8436a713a97a68ef5))
* **cli:** expose semantic capability surface in providers and doctor robot data ([af9aab1](https://github.com/non7top/bot-arxiv/commit/af9aab15563bbff0a4447c5613b89f3a0f26338e))
* **cli:** implement global --offline mode and hook provider/time filters ([123d837](https://github.com/non7top/bot-arxiv/commit/123d8373a7e5a7a561b8139e2645845cab4408ef))
* **cli:** inject fixed application clock for deterministic rank e2e tests ([8e4a523](https://github.com/non7top/bot-arxiv/commit/8e4a523efb3cdff3ef7f2312c831163e48cfa741))
* **cli:** route ingest/sync through bounded read-only sources ([bfb5f21](https://github.com/non7top/bot-arxiv/commit/bfb5f21f56c6da9aeac9e55a3f28c20338af6314))
* **cli:** translate user-facing output to English ([5b1a8f9](https://github.com/non7top/bot-arxiv/commit/5b1a8f9e147251882caa1b57577269d4ed3f8e2a))
* **cli:** translate user-facing output to English ([c1b2cdd](https://github.com/non7top/bot-arxiv/commit/c1b2cddd0944494ea4845f6428612ce875988158))
* **cli:** wire tool-activity facet filters into CLI, MCP and providers ([83fe0ac](https://github.com/non7top/bot-arxiv/commit/83fe0ac5800f348d355fbc3a63003a1b4c40ad32))
* **context:** project tool activities into context responses via ContextGraphStore ([1503712](https://github.com/non7top/bot-arxiv/commit/150371206ac5d373936c6bb7652b1ff8fe49ec8b))
* **discover:** let sync --discover find SQLite-sourced opencode ([fa459ee](https://github.com/non7top/bot-arxiv/commit/fa459ee2db3a64dd6fa4acd47aea83bc3a5bdfbe))
* **discover:** register grok-build and kimi-code canonical session roots ([bfd2e9c](https://github.com/non7top/bot-arxiv/commit/bfd2e9cace2c9d959cd0f739fc08f97a86e32e2b))
* **discover:** register the cline task-directory root ([c79a6d6](https://github.com/non7top/bot-arxiv/commit/c79a6d6314ffc9fa487aa71652f61d5e765793fc))
* **discover:** register the hermes canonical session root ([a6ad909](https://github.com/non7top/bot-arxiv/commit/a6ad9096efa8cf2f4965beec269ce4dc1721ea6d))
* **discover:** register the qoder canonical transcript root ([6cb287a](https://github.com/non7top/bot-arxiv/commit/6cb287a1d3874477f6b68f60c45bcc7913d0f9b4))
* **evidence:** add frozen semantic benchmark corpus and harness ([a08fff0](https://github.com/non7top/bot-arxiv/commit/a08fff048528c9369fe2fe2c887d65fb06c687b0))
* **handoff:** land real handoff-pack/v1 contract ([ea983cb](https://github.com/non7top/bot-arxiv/commit/ea983cbe769c890e00da6d60d9c0e6a747936b86))
* **handoff:** project tool activities into deterministic packs ([64c6e6d](https://github.com/non7top/bot-arxiv/commit/64c6e6d126e8daff0cff1e615be894d5b1acc27e))
* **install:** install and verify the asg alias on all platforms ([919b48e](https://github.com/non7top/bot-arxiv/commit/919b48ecfbbd4fbc9349df3f563caf6bc21333a8))
* **kimi:** index user prompts from turn.prompt and turn.steer records ([fe72de0](https://github.com/non7top/bot-arxiv/commit/fe72de0a23958c3dd3364cf4be72eaaa1ff00133))
* **list-sessions:** attach a bounded peek preview to list_sessions entries ([7fce3a3](https://github.com/non7top/bot-arxiv/commit/7fce3a3b54f324ad8607e8b06831069ba208baed))
* **maintenance:** tool activity retention policy with orphan scan and purge ([368325d](https://github.com/non7top/bot-arxiv/commit/368325d345dc6f0e30b259141609b51fb963c081))
* **mcp:** add retrieval mode param with semantic-candle wiring to search_sessions ([90adf2f](https://github.com/non7top/bot-arxiv/commit/90adf2fc0cf8730369d9c72ffc02dfd144cc8a18))
* **parser-version:** backfill stale parses via parser_version in sync ([fefb62e](https://github.com/non7top/bot-arxiv/commit/fefb62e5f5709574e499bc72b25af6dcb87723b0))
* **ports:** add bounded source streaming contract and honest ingest limits ([165ba21](https://github.com/non7top/bot-arxiv/commit/165ba210f3db76bcf2c4b19a8bfcbeda699bb9c1))
* **ports:** add typed tool-activity domain model and search facets ([c3263bb](https://github.com/non7top/bot-arxiv/commit/c3263bb04589c24cb651c0751f4981764df41ebf))
* post-reuse capability phase (snippet windows, index throughput, Hermes+Cursor SQLite variants) ([b1324b4](https://github.com/non7top/bot-arxiv/commit/b1324b475f1036718799c5c76ec8c0bfd33ddb24))
* preserve session identity across explicit relocation ([0657ea4](https://github.com/non7top/bot-arxiv/commit/0657ea4d2cee3442ca9d6f3dedeb54eab7e6a23d))
* preserve session identity across explicit relocation ([4a4b486](https://github.com/non7top/bot-arxiv/commit/4a4b486c05a54c07633c6f28d8f46f13d6f50179))
* **provider-claude:** filter injected pseudo-user noise envelopes ([e6aaa48](https://github.com/non7top/bot-arxiv/commit/e6aaa48202aa631d5b716cc784de8dcde4f88aef))
* **provider-codex:** filter AGENTS.md and environment_context user injections ([f1a90c1](https://github.com/non7top/bot-arxiv/commit/f1a90c13f72c70c3d086b63bea55334d691d99ab))
* **provider-cursor:** add bounded cursorDiskKV variant ([1dc2572](https://github.com/non7top/bot-arxiv/commit/1dc2572044d6add3689f18d416c698221157ee11))
* **provider-hermes:** add bounded sqlite state variant ([c8a2f56](https://github.com/non7top/bot-arxiv/commit/c8a2f56698846a934011f83b021dc53f6cae435d))
* **provider-pi:** report v2/v3 session-tree lineage instead of flattening it ([38392fe](https://github.com/non7top/bot-arxiv/commit/38392fe5635b1ef5bc12e85c68a2028a1dbe3461))
* **providers:** stream JSONL parse through bounded line readers ([dc593dd](https://github.com/non7top/bot-arxiv/commit/dc593dd82692897150753cfe5b8e9906a84d8b31))
* **rank:** prefer the caller current repo in lexical rank signals ([c65060c](https://github.com/non7top/bot-arxiv/commit/c65060cfce9bb3897f3ed5e7efbf7419f623664c))
* **rank:** wire the current-repo preference through the composition root ([fbb59d9](https://github.com/non7top/bot-arxiv/commit/fbb59d972ade57cc24abe6c8b161310426279972))
* **redact:** extend secret detection to ruleset v1.1 ([f9bac27](https://github.com/non7top/bot-arxiv/commit/f9bac276b172e9398934e118ebd312989d6fd059))
* **release:** add deterministic public-tree export and privacy gate ([df8a49d](https://github.com/non7top/bot-arxiv/commit/df8a49dc02b75a72d7b584ad9aab62cbca5e2cf3))
* **release:** add NOTICE with factual third-party attributions and ship it in archives ([04c5b63](https://github.com/non7top/bot-arxiv/commit/04c5b6341c7af83272788dd2454abd0f16daef70))
* **release:** publish a signed apt repository on GitHub Pages and document mise install ([6f17915](https://github.com/non7top/bot-arxiv/commit/6f17915c7c73b9c45dedea7b60bbae4100f1f62f))
* **release:** publish a signed apt repository on GitHub Pages and document mise install ([9074691](https://github.com/non7top/bot-arxiv/commit/9074691c4d8a24fb0024ecb1c9b17d11bb14a232))
* **release:** start the release from release-please, attest and sign the archives ([99b6513](https://github.com/non7top/bot-arxiv/commit/99b6513d99e0f04b409e95051cef28d5517053b7))
* **release:** start the release from release-please, attest and sign the archives ([666a165](https://github.com/non7top/bot-arxiv/commit/666a1655c1ac9d766bd0e1df22f8dd4f7a63ed93))
* **repo-identity:** persist privacy-safe repo slugs with --repo filter and status aggregation ([c4b2a54](https://github.com/non7top/bot-arxiv/commit/c4b2a54ba7425e7e8619de0da1f78ab2f61ce5d8))
* **repo-parity:** accept the repo filter on the MCP, Web and hook surfaces ([f2fd3a0](https://github.com/non7top/bot-arxiv/commit/f2fd3a01f4b3df384de2169d99e75bca3b8e8b05))
* **resume:** close resume execution contract (audit P1-2) ([4a345dd](https://github.com/non7top/bot-arxiv/commit/4a345ddd60def06838bf3face923caa377ef74e8))
* **resume:** extend resume builder with four evidence-backed providers ([40eec08](https://github.com/non7top/bot-arxiv/commit/40eec087d75f96a42bf290ee0c1f703c29b1a552))
* **retention:** bound message FTS projection at 16 000 chars ([b2f132e](https://github.com/non7top/bot-arxiv/commit/b2f132e7f5f02076eedc3a342a4b3c7730f9fafa))
* **search:** add data-selected semantic evidence gate and rename fuzzy-lexical mode (B4) ([d864207](https://github.com/non7top/bot-arxiv/commit/d864207a62b0a7a89ebff7d8cfe3ac1ce67e3551))
* **semantic:** add optional candle-e5 backend and offline model import ([590e6cf](https://github.com/non7top/bot-arxiv/commit/590e6cf63863a9988cdbca8dbdaf9c0090d3c25c))
* **serve:** harden loopback HTTP server against slowloris and spoofed origins ([86a3d74](https://github.com/non7top/bot-arxiv/commit/86a3d74eb355e59d3f611765ca352eb6d412ad98))
* **serve:** move the session token out of the query string into the fragment ([0f5d23f](https://github.com/non7top/bot-arxiv/commit/0f5d23f57d9db6acb59541e8956878e4b316fad3))
* **serve:** rebuild the Web UI on the cc-sessions-viewer design system ([71585dd](https://github.com/non7top/bot-arxiv/commit/71585dd22f76ef05f192cec7ec87dee670c750d1))
* **session-title:** derive display titles via custom &gt; ai &gt; first-user chain ([532d3ea](https://github.com/non7top/bot-arxiv/commit/532d3ea4e2529f6c58d330252923b4c38e2f12e6))
* **store:** add versioned journal retention compaction with preview CAS (B2) ([e552a3f](https://github.com/non7top/bot-arxiv/commit/e552a3f07ea45e09351ebb6d86635791868a1630))
* **tool-activity:** extract the tool records real claude/codex transcripts write ([788fbf5](https://github.com/non7top/bot-arxiv/commit/788fbf52eb358431b6bf4f519a63933601a97f66))
* **tui,handoff:** add search facet controls and authoritative role/sidechain projection ([6114ff5](https://github.com/non7top/bot-arxiv/commit/6114ff508867af69e90c0612316946f4397fb443))
* **usage:** add token usage observation model and canonical event port ([a426fef](https://github.com/non7top/bot-arxiv/commit/a426fef751a37ad71fa5e53e7e89fa04f0d61db4))
* **usage:** extract usage facts in the claude-code and codex adapters ([c639bde](https://github.com/non7top/bot-arxiv/commit/c639bde542f11653712ed541a5e065c8be12f90c))
* **usage:** persist usage events in a schema v15 sqlite projection ([aa93470](https://github.com/non7top/bot-arxiv/commit/aa934707d079371e792bd2856c13b4e387ffc843))
* **usage:** stage usage events through the application boundary ([d9bcd96](https://github.com/non7top/bot-arxiv/commit/d9bcd96987b993e4f5957186f80debf019643919))
* **usage:** surface usage totals in status and doctor ([09c7d73](https://github.com/non7top/bot-arxiv/commit/09c7d73788e2a3d98f5b68f5431ef03a5c345b70))


### Bug Fixes

* **aider,cline,hermes:** decode invalid UTF-8 lossily ([f8dacca](https://github.com/non7top/bot-arxiv/commit/f8daccad8012811beba6b7f317afbf9c93234c84))
* **antigravity:** index each step once across transcript and transcript_full ([520e0e6](https://github.com/non7top/bot-arxiv/commit/520e0e6996b1a941d1248296418d381f0aba5597))
* **antigravity:** index each step once across transcript and transcript_full ([4b12dd1](https://github.com/non7top/bot-arxiv/commit/4b12dd18225d9f59a13011d92e99c6ad80b46425))
* **antigravity:** index thinking, tool calls and system messages of a step ([ad62012](https://github.com/non7top/bot-arxiv/commit/ad62012c4bf159d57ae41c2605b2292e7e6cf930))
* **antigravity:** index thinking, tool calls and system messages of a step ([c7f55df](https://github.com/non7top/bot-arxiv/commit/c7f55dfa7868fccd966587fc24c5d5d13f1bbcc6))
* **antigravity:** read each chunk directory as one source instead of skipping it ([21fb3f4](https://github.com/non7top/bot-arxiv/commit/21fb3f47e6e29c314aa58e7487103dbd56de394a))
* **antigravity:** read each chunk directory as one source instead of skipping it ([9a2d8df](https://github.com/non7top/bot-arxiv/commit/9a2d8df3cf0b818cfbd0c56f11533ad58c747864))
* **antigravity:** show workspace and prompt title in search results ([d1718a2](https://github.com/non7top/bot-arxiv/commit/d1718a20537be3d6d56f73eed0383dc9ed7eda29))
* **antigravity:** show workspace and prompt title in search results ([58ba2ad](https://github.com/non7top/bot-arxiv/commit/58ba2ad25c7ed11dc2bf06f50025b7695e000d92))
* **antigravity:** skip chunk slices in discovery ([dd3f3f6](https://github.com/non7top/bot-arxiv/commit/dd3f3f6846d81e247ca1efb071bc22ae23dfbefd))
* **app:** refuse a resume preview whose token ends in a backslash ([4c4838f](https://github.com/non7top/bot-arxiv/commit/4c4838ffd6c79bee2cb28059dcbdb9667f5fd321))
* **benchmark:** normalize CRLF in frozen semantic fixture hash for cross-platform determinism ([224acc0](https://github.com/non7top/bot-arxiv/commit/224acc0137eea49c99ab964e5c138c827177cbc8))
* **benchmark:** put --db/--output before the command name ([fc6fe5e](https://github.com/non7top/bot-arxiv/commit/fc6fe5e32585690958cabfd05f6947df64003f5e))
* **benchmark:** use --max-items instead of unsupported --limit ([0a42d14](https://github.com/non7top/bot-arxiv/commit/0a42d14e283bc92a37e81bdee1aa70c2960a1593))
* **capability:** correct antigravity source_span to native ([7434092](https://github.com/non7top/bot-arxiv/commit/743409236c0ff5cc825e3446fe4b437b8d49cc38))
* **capability:** correct the handoff column under-claim and guard it ([5034838](https://github.com/non7top/bot-arxiv/commit/503483814cb6bb150cbe816637228fc2d2be7a21))
* **capability:** correct the incremental column under-claim and guard it ([2d23ca3](https://github.com/non7top/bot-arxiv/commit/2d23ca3f777d4d46a7bdc1b567486758a789ba27))
* **capability:** drop aider tool_activity over-claim ([8704ac9](https://github.com/non7top/bot-arxiv/commit/8704ac9fa00c9cae1991158bbb817dac2d97abdf))
* **capability:** drop the codex context over-claim and guard the column ([8f9fcef](https://github.com/non7top/bot-arxiv/commit/8f9fcef20629a71ae4d5d6191ecbaf376a66d0ec))
* **ci:** call reusable quality workflow before release builds ([419be63](https://github.com/non7top/bot-arxiv/commit/419be6371be0df594534ec5517a928a69ec61408))
* **ci:** clear clippy and advisory failures on main, disable Windows and macOS ([37881bc](https://github.com/non7top/bot-arxiv/commit/37881bceae0f648c86beb4bce1e48491f7fa8267))
* **ci:** make the repo-probe overlap and resume-args cwd checks alias-aware ([db41494](https://github.com/non7top/bot-arxiv/commit/db41494e6bc0c5f9078b9f51f475e5b4b5b27e52))
* **ci:** pin shared release-please workflows and scope the write token to the job ([cf9f79c](https://github.com/non7top/bot-arxiv/commit/cf9f79cd49b520d61a3a84da017a82d0d4119eb1))
* **claude,antigravity:** decode invalid UTF-8 lossily ([a4b5ccf](https://github.com/non7top/bot-arxiv/commit/a4b5ccf7f0f9c53715e56be79a3e8788d445a754))
* **claude:** do not count filtered noise as skipped ([1c7ce0d](https://github.com/non7top/bot-arxiv/commit/1c7ce0d38911d07c34bbefa295818fdffc4e7111))
* **claude:** do not count filtered noise as skipped ([1f7df06](https://github.com/non7top/bot-arxiv/commit/1f7df06dd52503d9b9354c509acb1adc812f5596))
* **claude:** index queued prompts and use the custom title as the session title ([df9f4e4](https://github.com/non7top/bot-arxiv/commit/df9f4e425e7108e36a2456f7ab6dcf384915e847))
* **claude:** index queued prompts and use the custom title as the session title ([e3c65f2](https://github.com/non7top/bot-arxiv/commit/e3c65f221faaca6ca950326ea040c1f17d5e83f6))
* **claude:** keep the whole tool call input in the message text ([a6127fc](https://github.com/non7top/bot-arxiv/commit/a6127fc1c274c9ac0cd4399917b6979aeeabe79c))
* **claude:** keep the whole tool call input in the message text ([abf9345](https://github.com/non7top/bot-arxiv/commit/abf934557e8185beb2b9287783f6ddaf2d3ab737))
* **cli:** document serve and intercept model/index sub-word help flags ([8977ddd](https://github.com/non7top/bot-arxiv/commit/8977ddd04d8307d8e6dca194b99651c499c006fa))
* **cli:** gate platform-specific path assertion ([805735c](https://github.com/non7top/bot-arxiv/commit/805735cfac88dc7c3330880e0ab3454f831ac63d))
* **cli:** gate tail health by manifest and repair empty placeholders ([6979aa9](https://github.com/non7top/bot-arxiv/commit/6979aa9c3d0aad687430cde776a98db1f919660f))
* **cli:** list every real command in the unknown-subcommand hint ([3d55b9c](https://github.com/non7top/bot-arxiv/commit/3d55b9cefa3843196f08fea1e1fc41df730130ec))
* **cli:** match hardcoded 0.3.0 version strings to the 0.1.0 workspace version ([9014546](https://github.com/non7top/bot-arxiv/commit/9014546f73376d2c371c3fc08be6e227536654c8))
* **clippy:** collapse peek if-chain and drop useless into_iter conversions ([759ab54](https://github.com/non7top/bot-arxiv/commit/759ab54cf4733283a91ae5f171472185a18c1278))
* **clippy:** resolve needless_bool in relocation and resume args test ([88feef4](https://github.com/non7top/bot-arxiv/commit/88feef4b6e53364c2482d0b2ac2a2f53bc4de343))
* **cli:** stop sending a refused write to check the --db path ([6cd1e6f](https://github.com/non7top/bot-arxiv/commit/6cd1e6f6b43f2d9c42a080b2679a6d8a5d801f72))
* **cli:** thread offline flag through serve dispatch and error mapping ([644e258](https://github.com/non7top/bot-arxiv/commit/644e25856878b44c976c97389dce27b75e18caeb))
* **deps:** move candle to 0.11 for the patched zip ([466ed2e](https://github.com/non7top/bot-arxiv/commit/466ed2e79026090f8a6a7f365d91798654d58a4d))
* **deps:** restore Rust 1.90 SQLite compatibility ([27a39e7](https://github.com/non7top/bot-arxiv/commit/27a39e742ecebb5dfa42f2071583acb3a90229f9))
* **deps:** update advisory-flagged crates and move to rusqlite 0.41 ([3949a93](https://github.com/non7top/bot-arxiv/commit/3949a9320d3f748bc0dbd68f904690393c3e04ff))
* **discover:** disambiguate identical pi/openclaw formats by canonical root ([82f0f26](https://github.com/non7top/bot-arxiv/commit/82f0f269a89404e8f80cd761e6950c7211a574e3))
* **discover:** skip unreadable sources ([48b6779](https://github.com/non7top/bot-arxiv/commit/48b67794a1e67f14c46cff3857f53d7b3ac41b0a))
* **discover:** skip unreadable sources ([14d33df](https://github.com/non7top/bot-arxiv/commit/14d33df9658460bd09aaacbf5d0f23825a3f3266))
* **domain:** make context ordering a total order ([f241e01](https://github.com/non7top/bot-arxiv/commit/f241e018d76792ca1441e2bfc499871fd825501e))
* **evidence:** allowlist the synthetic paths in golden fixtures and serve test ([f3ccc12](https://github.com/non7top/bot-arxiv/commit/f3ccc128df587af904b0b91b7102446c9861f108))
* **evidence:** exit non-zero when the open-source gate misses a threshold ([ce2f416](https://github.com/non7top/bot-arxiv/commit/ce2f41636416ed0115422bcde7cdccd6f5ba6f80))
* **evidence:** parse robot envelopes without Unicode line splitting ([879bab3](https://github.com/non7top/bot-arxiv/commit/879bab320efdb715571612ba6c7fe4d118b3a394))
* harden source lifecycle, partial scans and context ordering ([124fb57](https://github.com/non7top/bot-arxiv/commit/124fb57e52c051b90e2f308a24487352fdb5ac5d))
* **hooks:** fail non-blocking instead of blocking the prompt ([3788b8b](https://github.com/non7top/bot-arxiv/commit/3788b8b12c2b8fa5e211b82ceb08244d6c6fb114))
* **hooks:** write the Claude Code hook contract to stdout, or nothing ([71c723f](https://github.com/non7top/bot-arxiv/commit/71c723f708c9057c480ca715901104cb0d59c29d))
* **index-projection:** version the FTS projection so stale stores refuse instead of returning wrong hits ([fae8d65](https://github.com/non7top/bot-arxiv/commit/fae8d650f1b2125fa3a9501d79604b009273a5e6))
* **ingest:** decode invalid UTF-8 lossily ([8c1db05](https://github.com/non7top/bot-arxiv/commit/8c1db05d1057d28dba2560d609befacc77fbca83))
* **ingest:** raise the record cap from 8 MiB to 128 MiB ([3415174](https://github.com/non7top/bot-arxiv/commit/34151749b383e1328f24fadb661a84402fdaea0c))
* **ingest:** raise the record cap from 8 MiB to 128 MiB ([b7cd666](https://github.com/non7top/bot-arxiv/commit/b7cd666e2bd9e0e7f2f1d5511e98264ba335496c))
* **ingest:** skip an oversized record instead of refusing the file ([f31eb47](https://github.com/non7top/bot-arxiv/commit/f31eb47c3eced9cda101ed6bf2aac585452c45e1))
* **ingest:** skip an oversized record instead of refusing the file ([4de919f](https://github.com/non7top/bot-arxiv/commit/4de919f490bc18c21fb86ab142b74da9dca48c10))
* **install:** delegate root installer scripts to canonical scripts/install ([5999917](https://github.com/non7top/bot-arxiv/commit/59999172fad7a78dc36cdebf2feb490a338917aa))
* **install:** repair gate smoke flag style and self-copy hazard ([81c498a](https://github.com/non7top/bot-arxiv/commit/81c498a1a6ea47ad9f68e9a49cb74198c0139ba2))
* **install:** restore the executable bit on the remaining shell entry points ([ed7faa6](https://github.com/non7top/bot-arxiv/commit/ed7faa605c68d4b868f6e256e222a43cf6d33281))
* **lineage:** classify sidechain parent edges as subagent relation ([e339d64](https://github.com/non7top/bot-arxiv/commit/e339d645c34dc3a66e26fdb52e26aa5f23109c06))
* **list:** derive the payload byte estimate from the lossy rendering ([4cd7e58](https://github.com/non7top/bot-arxiv/commit/4cd7e58f4977d2c751c86f44629d0b0d71214f3d))
* **mcp:** accept canonical provider aliases in e2e schema and apply fmt ([5268cd5](https://github.com/non7top/bot-arxiv/commit/5268cd5d71027633882bdd9ce41dcafbbe130e18))
* **mcp:** answer non-UTF-8 stdin with -32700 and enforce declared schema bounds ([399d209](https://github.com/non7top/bot-arxiv/commit/399d209ef5296efbc833f4a2d986ea6c853af592))
* **mcp:** echo non-default facets, project all 16 matrix rows, unify web providers envelope ([11d651f](https://github.com/non7top/bot-arxiv/commit/11d651fea9992763823509d3727d3fb8a8209756))
* **mcp:** project doctor through the same code as the CLI doctor ([1062dae](https://github.com/non7top/bot-arxiv/commit/1062dae3787193ed4edc480803f0a70b2faf8ab4))
* **mcp:** report cross-boundary redaction status in tool results ([8762e26](https://github.com/non7top/bot-arxiv/commit/8762e261da91b8cedc0d0a0f14975824daf2a93b))
* **notice:** correct over-claimed reuse rows and add backend error diagnostic ([2b5c6ab](https://github.com/non7top/bot-arxiv/commit/2b5c6ab14f63f092545030c7d98c6921f6487ddd))
* preserve SQLite sessions and unify search behavior ([a20e8ab](https://github.com/non7top/bot-arxiv/commit/a20e8abed514d3536a45ec4dc9ccda7ec3bbd425))
* **privacy-scan:** repoint the CLI allowlist entries at src/lib.rs ([cacd82d](https://github.com/non7top/bot-arxiv/commit/cacd82d07337656e8bb5306f2a44ef560565da0f))
* **privacy:** drop hardcoded operator username and scan all tracked paths ([1624f58](https://github.com/non7top/bot-arxiv/commit/1624f5886aecb66fd11e1a74a85bed2c3ad2ab71))
* **provider-aider:** reconstruct roles by channel, not per line ([3b58201](https://github.com/non7top/bot-arxiv/commit/3b58201c9570d586fe6be8cf5e191ef5fab4cf97))
* **provider-claude:** declare the adapter's own skipped record types ([a9dc318](https://github.com/non7top/bot-arxiv/commit/a9dc318d29180f100f472ba16c5ebfb1ef287a5f))
* **provider-claude:** index extended thinking block prose ([a8dc0e5](https://github.com/non7top/bot-arxiv/commit/a8dc0e529fa7d04e2876e8765c78137c4cbb79df))
* **provider-codex:** parse string-shaped content and filter injected noise within it ([7649411](https://github.com/non7top/bot-arxiv/commit/76494117d0fa57cba58477ac775672f304c08264))
* **provider-grok:** accept object-shaped ACP content chunks ([7b911e2](https://github.com/non7top/bot-arxiv/commit/7b911e2ca9e1a42ee6403abea9e569708964b029))
* **provider-hermes:** count unread state.db rows as skipped ([a87cdf7](https://github.com/non7top/bot-arxiv/commit/a87cdf773b337a7354ad2301418027c261509211))
* **provider-opencode:** de-flake temp db file naming and clean up after use ([861240e](https://github.com/non7top/bot-arxiv/commit/861240ef224eba93c372e26091fa763ce738ffb2))
* **provider-pi:** index thinking block prose instead of dropping the record ([0f6f3fe](https://github.com/non7top/bot-arxiv/commit/0f6f3febb9956bf0141f48a725dafaea160dd55b))
* **providers:** correct discover under-claims and guard the column ([68665a7](https://github.com/non7top/bot-arxiv/commit/68665a7b029534694c97facfa47e77d7298336d2))
* **providers:** decode invalid UTF-8 lossily in line providers ([662ffd3](https://github.com/non7top/bot-arxiv/commit/662ffd39b9087e99d840dd2b83af28b9e20c532b))
* **providers:** stop inventing per-message native ids ([16a98e4](https://github.com/non7top/bot-arxiv/commit/16a98e42842d554a0a81d6ac272214f0fac7a948))
* **providers:** unlink SQLite temp copies after the connection closes ([2a1f062](https://github.com/non7top/bot-arxiv/commit/2a1f0620520c20a635d4cebe794171c1e1d690cf))
* **qoder:** stop claiming Codex rollout envelopes as session headers ([5cc95d8](https://github.com/non7top/bot-arxiv/commit/5cc95d88756eb80c30d50e60976843407aec5965))
* **redaction:** cover fine-grained GitHub PATs and embedded AWS secret keys ([0edb2dd](https://github.com/non7top/bot-arxiv/commit/0edb2dd6380aa0ef3c41f052e46fb06da2cf3c8f))
* **redaction:** keep numeric contract fields out of key-name redaction ([25c1aa6](https://github.com/non7top/bot-arxiv/commit/25c1aa660945b86e59b5ce4f978b18dcb05eedca))
* **redact:** redact every secret span, not just the first sixteen ([a554b64](https://github.com/non7top/bot-arxiv/commit/a554b6472f1a786dd85d3523ca6d4b7912fd68dd))
* **rehearsal:** fail the consistency harness on a result set with nothing in it ([27ba916](https://github.com/non7top/bot-arxiv/commit/27ba916f131168df4f8425e351a01ee92f0af0b4))
* **release:** assert the documented silent-hook contract in verify-release ([d1ef2c6](https://github.com/non7top/bot-arxiv/commit/d1ef2c6658a1a9e841f5a518a76a3f419f59e81b))
* **release:** decode asg robot output as utf-8 in the verifier ([956f6a3](https://github.com/non7top/bot-arxiv/commit/956f6a3afb5fc536e45f0081fe2295b0d5bbb8dd))
* **release:** give the publish job a repository for gh to act on ([6e6a001](https://github.com/non7top/bot-arxiv/commit/6e6a001fd2de38ddde7ca79695fb3fffdb35f8c7))
* **release:** keep the hook check injectable and pin both directions in tests ([c83679e](https://github.com/non7top/bot-arxiv/commit/c83679e82c277f4a3e62543402bfcb4c5a31a939))
* **release:** keep the release verifier printable on a non-UTF-8 code page ([d54da19](https://github.com/non7top/bot-arxiv/commit/d54da19600693a4ca532a6c8ae391d186d7aec28))
* **resume:** stop transcript data from injecting shell commands into the preview ([3fc92b8](https://github.com/non7top/bot-arxiv/commit/3fc92b8969fe3f43773c4d821f1684c79e0efe30))
* **robot:** publish facets echo in schema v1.1 and align flag skip lists ([660fbc7](https://github.com/non7top/bot-arxiv/commit/660fbc76d0e865f6f1f0ba3d4f7c25370b4551c0))
* **scripts:** keep benchmark fixture parent chains within-file ([4fdaf97](https://github.com/non7top/bot-arxiv/commit/4fdaf97e55aac840256c9e0b57a8a083973cae1e))
* **search:** charge the always-emitted null hit fields against the byte gate ([7e8b36f](https://github.com/non7top/bot-arxiv/commit/7e8b36f3597fd628dc2de4808baa8b2355feaa0f))
* **search:** index the whole message instead of its first 16,000 characters ([e5ad09d](https://github.com/non7top/bot-arxiv/commit/e5ad09d0d0102be8c32d3491260485173aaf9b55))
* **search:** index the whole message instead of its first 16,000 characters ([148d384](https://github.com/non7top/bot-arxiv/commit/148d3845b1742d80ca1457e29a51f70d1f620855))
* **search:** judge grouped has_more by consumed groups, not the sentinel ([65a5c56](https://github.com/non7top/bot-arxiv/commit/65a5c564ec29a4a788ed0ba1fc9c4063c683070e))
* **search:** keep the has_more sentinel alive across the noise filter ([f1bad87](https://github.com/non7top/bot-arxiv/commit/f1bad873f9ba75d832af519d5f18a1b3368c7645))
* **search:** pin the hybrid fusion window so pages partition one order ([faad1e3](https://github.com/non7top/bot-arxiv/commit/faad1e37a263f7e09bc0a3425f4bb274c0ccf88e))
* **search:** rank pages over one offset-independent window ([523a15d](https://github.com/non7top/bot-arxiv/commit/523a15d583224aaa640410009df495b9fb7a0100))
* **security:** name every real redaction kind and guard the policy ([8cfd95e](https://github.com/non7top/bot-arxiv/commit/8cfd95ec9dec1731ef4cc5abf728bd52bb762a5d))
* **security:** redact error envelopes and mask provider io source paths ([65de411](https://github.com/non7top/bot-arxiv/commit/65de411ce889e2fb0f8c935c2719eaeb94bff03a))
* **security:** redact MCP error frames and hook headers, constant-time serve token, frame-ancestors CSP, deny HTTP-client crates ([68a8ba9](https://github.com/non7top/bot-arxiv/commit/68a8ba98c8dfbb65dac53ab275d6b7eb894920b7))
* **serve:** accept exactly MAX_HEADER_COUNT request headers ([34423c1](https://github.com/non7top/bot-arxiv/commit/34423c1d949f890b08c229dee3757ed5ab9ce2df))
* **serve:** fail closed when the Origin header is duplicated ([58b3a71](https://github.com/non7top/bot-arxiv/commit/58b3a718ad629b9883e0089423393adb02af71ee))
* **serve:** keep accepted sockets blocking so read deadlines apply ([69f0c20](https://github.com/non7top/bot-arxiv/commit/69f0c205cccc1a79491a57e48050ff7529a99364))
* **serve:** let the fragment-based UI page load without a token ([6ea78e1](https://github.com/non7top/bot-arxiv/commit/6ea78e1dcf2c20e316a91d64f6ab2a0049dbbf7d))
* **serve:** make the [hidden] attribute actually hide the Web UI regions ([c24fc3d](https://github.com/non7top/bot-arxiv/commit/c24fc3d8c03e1e4e4a7f036511a20ec94dbf7480))
* **serve:** match the argv guard to what the parser actually compares ([f2b7837](https://github.com/non7top/bot-arxiv/commit/f2b7837fd2cb163b9a4fc3ed3d8d19df9de5c9e8))
* **serve:** reject flag-shaped request values instead of re-parsing them ([c7c9287](https://github.com/non7top/bot-arxiv/commit/c7c9287fd0622219b6555f3147474a4be3477d8d))
* **serve:** repair ten defects in the embedded web UI ([e1df720](https://github.com/non7top/bot-arxiv/commit/e1df7201fabc942beb642830155254599a6c659d))
* **serve:** thread db path through dispatch call ([a5eb2c3](https://github.com/non7top/bot-arxiv/commit/a5eb2c3c65204ea7d51eca05903791d7608f6e05))
* **spikes:** make three spike manifests standalone workspaces ([31dea88](https://github.com/non7top/bot-arxiv/commit/31dea888d18b163ffb1950fd54309675ec9bb5ed))
* **sqlite:** dedupe repeated identical tool activities within one source ([9c996dc](https://github.com/non7top/bot-arxiv/commit/9c996dc36c1929522004e91ba571c50cbc0848a7))
* **sqlite:** reject ambiguous legacy source locators ([2b8f895](https://github.com/non7top/bot-arxiv/commit/2b8f89562e43bd1f68ad3c8e5cf8ccc9281f9af2))
* **sqlite:** support current Clippy slice lint ([ada5f21](https://github.com/non7top/bot-arxiv/commit/ada5f210b649b86df1395a9907c1cb63c61fec64))
* **storage:** guard JSON projections against legacy payloads ([461a359](https://github.com/non7top/bot-arxiv/commit/461a35978d87851dfe9dc8a70996494d6a96efa3))
* **storage:** let the unchanged-source fast path recognise container entities ([dc7ea27](https://github.com/non7top/bot-arxiv/commit/dc7ea27e899e61ae65659e3b8c14156ab67e5aa1))
* **store:** keep the repo-identity projection across open-time self-heal ([c93d481](https://github.com/non7top/bot-arxiv/commit/c93d481157bab6179d1c309ab4700455f951957f))
* **store:** tell the two message-conflict refusals apart ([cddc82b](https://github.com/non7top/bot-arxiv/commit/cddc82ba2705e7173f25b7528136199469e94e75))
* **sync:** bump parser version so Antigravity sources re-ingest ([5d28e66](https://github.com/non7top/bot-arxiv/commit/5d28e66eb6ad03bae79d8df29e58ffcf554f615a))
* **sync:** bump parser version so Antigravity sources re-ingest ([339663c](https://github.com/non7top/bot-arxiv/commit/339663c0e5ad817f26c6708cc0fe957ccc0ecf10))
* **sync:** defer a source that changes mid-read instead of failing the run ([36389b8](https://github.com/non7top/bot-arxiv/commit/36389b8f95cc200b555cddb7096fc1e0cdef4ad3))
* **sync:** keep messages of transcripts removed from disk unless --prune ([4e9f72d](https://github.com/non7top/bot-arxiv/commit/4e9f72df73e1a3960c9ac962cd90fcc31fbe4055))
* **sync:** keep messages of transcripts removed from disk unless --prune ([0ee9d50](https://github.com/non7top/bot-arxiv/commit/0ee9d50380300a7303bb841bbc011fe130611dae))
* **sync:** resolve provider by canonical root for explicit sync and ingest ([98b5fbc](https://github.com/non7top/bot-arxiv/commit/98b5fbc809e1a9866118b0ce7e31451862c8e102))
* tighten empty-source proof and partial-scan diagnostics ([107578d](https://github.com/non7top/bot-arxiv/commit/107578d90e4711d931d677cfbdb56d9829fcdc94))
* **tui:** neutralize provider control characters in the render path ([658f4e6](https://github.com/non7top/bot-arxiv/commit/658f4e6bd1270c07cbed7768cb42f7e340cbcd4f))
* **tui:** scope the status line truncation facts to the current screen ([3f76abf](https://github.com/non7top/bot-arxiv/commit/3f76abf84fd04949754e1e5b9f7db689e1f44190))
* **tui:** show the hit snippet in the Results list ([48fe919](https://github.com/non7top/bot-arxiv/commit/48fe919a843415d6b80dec691b6c23caca8bf0b4))
* **web:** accept canonical provider ids (claude-code/codex) alongside legacy aliases ([8b60369](https://github.com/non7top/bot-arxiv/commit/8b603691ba57938efd225c5e7cc1e9d5750925d7))


### Performance Improvements

* **cli:** overlap the two repo-identity git probes and keep the contract exact (B8) ([890895f](https://github.com/non7top/bot-arxiv/commit/890895f40772fc7a9164633c2647649ca2d46355))
* **cli:** skip redundant post-read verification for unchanged sync sources ([de33e75](https://github.com/non7top/bot-arxiv/commit/de33e75a8dbb051004aeed8cc7e1ee00386ca0bc))
* **cli:** stop duplicate git probes on read paths (B1) ([4a1aa28](https://github.com/non7top/bot-arxiv/commit/4a1aa28c289f19fb3d5d2fc6131f0702e2a53d2f))
* **semantic:** cache loaded Candle model in-process for long-lived entry points ([fc82937](https://github.com/non7top/bot-arxiv/commit/fc829379d064ecec85fe66ced5fa82bc540d6ad1))
* **sqlite:** raise write-connection page cache for bulk ingest ([490e0ba](https://github.com/non7top/bot-arxiv/commit/490e0ba60b4e8f44330183ae8e86445cf637cfea))
* **sqlite:** reuse one durable batch manifest per commit ([525a0c6](https://github.com/non7top/bot-arxiv/commit/525a0c60bd8af357bf3f8f0baaef897dd6c89394))
* **sqlite:** reuse preloaded catalog state in the late no-op probe ([fd918f1](https://github.com/non7top/bot-arxiv/commit/fd918f196503ab0d0230f1162dc4b54a12f2c35c))
* **sqlite:** scope alias regeneration to batch-touched entities ([5ba9939](https://github.com/non7top/bot-arxiv/commit/5ba9939bcffe8366fb37cf6d9930c5c2cb3f5df1))
* **sqlite:** scope commit state loads to the batch ([748c720](https://github.com/non7top/bot-arxiv/commit/748c720c822edf370a944eec0084b6463b1d0f04))

## [Unreleased]

> Planned first public version: `0.1.0`. No tag or release has been published.

### Added

- Cursor `state.vscdb` gains a second, additive variant (`cursor/disk-kv-v1`)
  covering the `cursorDiskKV` table (`composerData:<id>` metadata +
  `bubbleId:<composerId>:<bubbleId>` bodies), a surface the ItemTable-only
  adapter never read. Variant selection is decided by the bytes alone
  (`cursorDiskKV` plus a `composerData:` key vs. ItemTable `chatdata`/`prompts`):
  the two variants are mutually exclusive, and a double claim or a broken shape
  is refused instead of guessed. Messages follow `fullConversationHeadersOnly`
  strictly - never KV key, rowid or insertion order (pinned by two synthetic
  fixtures whose KV insertion orders are shuffled) - and a missing, NULL,
  malformed, wrong-shape or invalid-UTF-8 bubble keeps its slot, is counted in
  `skipped` and is named with its exact storage key instead of silently
  disappearing. Tool input prefers `rawArgs` and falls back to `params`, accepts
  object and JSON/plain-string encodings, and is only ever treated as text
  (never executed). Every database is read through one pinned read transaction
  on a private copy of the captured snapshot: the parser never opens the source
  file, so source DB/WAL/SHM stay untouched and a concurrent commit cannot
  change one parse's observation. Messages report no adopted native id
  (`bubbleId` is a composer-scoped storage-key component and Cursor's private
  storage has no official version contract), so canonical message identity
  stays document-scoped; verbatim composer/bubble ids appear only as
  observations. Composers, headers, cells and total bytes are bounded, and
  exceeding a bound fails the source explicitly instead of truncating it.
  Evidence: BLAKE3-pinned synthetic goldens plus adversarial unit tests in
  `crates/agent-session-grep-provider-cursor/` and CLI ingest/search/bad-bubble
  end-to-end tests in `crates/agent-session-grep-cli/tests/cursor_disk_kv.rs`.
  Maturity stays Experimental: no official versioned storage contract was
  located, so only the pinned Wake implementation and the synthetic probes
  support the format (recorded in the crate's golden PROVENANCE).
- Hermes `state.db` sessions are now indexed by a second, additive variant
  (`hermes/sqlite-state-v1`) covering `~/.hermes/state.db` and
  `~/.hermes/profiles/<name>/state.db`, a surface the JSON-only adapter never
  read. Variant selection is decided by the bytes alone (SQLite header plus the
  `sessions`/`messages` key columns vs. a JSON object document), so the two
  variants are mutually exclusive and a double claim is refused instead of
  guessed. Each database is read through one pinned read transaction on a
  private copy of the captured snapshot: the parser never opens the source file
  (the capture step's read-only WAL attach can still write `-shm` read marks, as
  recorded in the crate's golden PROVENANCE), so a concurrent committed write
  cannot change what one parse observes. Sessions are enumerated per database, messages follow
  `ORDER BY timestamp, id`, REAL unix seconds are normalized to millisecond UTC
  instants, and NULL timestamps stay absent instead of being back-filled from
  `started_at`. Both documented tool-call shapes (`{name,arguments}` and
  `{id,function:{...}}`) are decoded, but every call/result association stays
  non-authoritative: no native call id is synthesized, no parent edge and no
  tool activity is emitted, and unmatched or ambiguous associations are reported
  as bounded diagnostics. Message rowids are not adopted as canonical identity
  (they are per-database and reused), so messages keep document-scoped ids — the
  same decision recorded for Pi. Rows, cells, total bytes and tool calls are
  bounded, and exceeding a bound fails the source explicitly instead of
  truncating it. Evidence: a BLAKE3-pinned synthetic `state.db` golden plus unit
  tests for ordering, NULL handling, bad rows, both tool-call shapes, budgets
  and WAL/source immutability under
  `crates/agent-session-grep-provider-hermes/`, and a CLI end-to-end
  profile-isolation and search test in
  `crates/agent-session-grep-cli/tests/hermes_state_db.rs`. Known gaps: no
  discovery root for `state.db` yet, and an already registered shallower
  installation root currently absorbs a profile database — both recorded in
  `docs/product/PROVIDER-BETA-READINESS.md`.
- The loopback `serve` URL now carries its session token in the URL **fragment**
  (`http://<addr>/#token=…`) instead of the query string. A fragment is never
  sent to the server, so the token cannot reach a request log, an access log,
  or the `Referer` header of a later navigation; the embedded UI reads it from
  `location.hash`, still accepts a query-string token for a hand-typed or
  bookmarked URL, and strips the token from the visible URL either way so it
  does not persist in browser history. Idea from cc-sessions-viewer's
  `web-server-mode.md` (that repository has no LICENSE file — spec-level idea
  only; the implementation matches our existing token handling).

- `kimi-code` now indexes the user's own prompts. Kimi writes them as
  `turn.prompt` (and `turn.steer` for a mid-turn correction) with the text in a
  top-level `input` block array, not as `context.append_message`; the adapter
  parsed only the latter, so the highest-value text in a Kimi session — what the
  user actually asked — never entered the index, and the golden fixture carried
  no such record for a test to catch it. Both record types now emit as user
  messages in file order, with the record shape taken from the upstream ctx
  adapter's real-shape fixture. `context.append_loop_event` step/tool events
  stay unparsed on purpose: they are tool activity rather than messages, and
  wire.jsonl carries no per-message native id to anchor them to.

- Pi session-tree lineage is now reported instead of silently flattened. Pi
  format v2/v3 files are a parent-linked tree (`version` on the `session`
  header, per-record `id` + `parentId`; two records sharing one `parentId` are
  a retried/abandoned branch). The adapter still indexes **every** branch's
  text in file order — search completeness comes first — but the parse report
  now carries an explicit diagnostic naming the declared version and the number
  of lineage-bearing records, and `probe` reports both as matched evidence. No
  parent edges are emitted: canonical message identity adopts a provider native
  id verbatim and without a provider namespace, while real Pi record ids are
  8 hex characters scoped to one file, so promoting them would merge messages
  from different sessions onto one entity. `context` therefore stays
  Unsupported with the reason recorded per row — the blocker is
  document-scoped native message identity in the composition root, not a
  missing format fact. Pinned by a new synthetic branch fixture
  (`crates/agent-session-grep-provider-pi/tests/golden/v3-branched.jsonl`,
  BLAKE3-pinned, both branches indexed) plus positive/negative diagnostic
  guards in the golden and property suites.
- Repo filter parity across the machine surfaces: the MCP `search_sessions`
  tool takes `repo` (declared in its tool schema with the same length bound
  the derivation uses, enforced at runtime), the Web/loopback search routes
  forward a `repo` query parameter, and `hook <event>` takes `--repo` — all
  with the CLI `--repo` semantics (verbatim three-segment `host/owner/name`
  slug; blank values are `invalid_request`, never a silent "no filter").
  `generate_handoff` keeps no repo dimension on either surface.
- Repo identity (schema v16 `session_repo_slugs` projection): sessions are
  grouped by the `host/owner/name` slug derived from their pair-observed
  working directory via local git detection (`git rev-parse --show-toplevel`
  + `remote get-url origin`, cached per directory — Recall's repo identity
  and sessiongrep's `find_repo_root` patterns). Only the three-segment slug
  is stored — absolute paths never enter the projection (privacy contract).
  A stored row means detection succeeded; no row means unknown (honest
  degradation — directories that no longer exist, non-git directories, or
  remotes without `origin` are never guessed). The projection rebuilds in
  the same transaction as `session_fts` (affected-session commits and
  `index rebuild`), and is removed with its session. `search --repo <slug>`
  filters hits to sessions of that repo; `status` reports per-repo session
  counts (`repos` key, sessions desc + slug asc). Detection failures never
  fail sync or index.
- Token usage tracking (usage dimension, schema v15 `usage_events` +
  `usage_event_membership` projection): only numbers the provider format
  explicitly gives are recorded — never estimated from text length or any
  other proxy. `claude-code` extracts observed per-message `message.usage`
  (input/output/cache_read/cache_write, anchored to the assistant record's
  uuid); `codex` derives per-event increments from `event_msg/token_count`
  cumulative totals under monotonic validation (98% stale-regression guard,
  fork-child inherited baseline absorbed, per Recall's derivation rules).
  Session-level events (no message anchor) are stored with a NULL message id —
  anchors are never invented. A stored row means "the provider reported
  usage" (coverage marker: absence of rows means unknown, not zero).
- `status` reports usage totals (`usage.sessions` + five bucket sums +
  observed/derived event counts); zero-session usage is reported as "no
  usage facts", distinct from a missing projection. `doctor` reports
  `usage_storage: true` and orphaned usage projection counts, purged by
  `index purge-activities` in the same transaction.
- Per-provider `usage` capability column (capability matrix + robot
  `providers` envelope): `claude-code` Native, `codex` Derived; the other 12
  implemented providers honestly report Unsupported with per-format evidence
  comments (pi/kimi-code/tencent-codebuddy/cline/opencode/cursor/grok-build
  formats carry usage fields but their adapters lack per-message native ids
  or field parsing; aider/hermes/antigravity/openclaw/qoder formats carry no
  usage facts).

- 16-provider capability matrix (`agent-session-grep-ports`) with deferred
  provider rows (`deepseek-harness`, `zcode`) and per-provider maturity grading.
- Provider adapters for the 14 implemented, Experimental providers:
  `claude-code`, `codex`, `grok-build`, `antigravity`, `opencode`, `pi`,
  `hermes`, `cursor`, `kimi-code`, `openclaw`, `qoder`, `tencent-codebuddy`,
  `cline`, and `aider`. Each adapter has evidence-backed synthetic fixtures;
  DeepSeek Harness and ZCode remain deferred because no transcript evidence is
  available.
- Source installers install both `agent-session-grep` and `asg`: Windows uses
  two executable copies; Unix uses a managed symlink or wrapper. Upgrade and
  uninstall are idempotent and refuse unrelated aliases.
- `handoff <query>` CLI subcommand — deterministic handoff-pack/v1 generation
  with evidence/inference separation and budget truncation.
- `resume <session-id>` CLI subcommand — dry-run by default (prints the
  provider command, original working directory, and permission mode);
  `--yes` spawns the provider in that directory. Providers whose resume
  command is unverified report `available:false` rather than a fabricated
  command.
- `search --mode lexical|semantic|hybrid` — retrieval mode selection. The
  default vector mode uses bigram hashes for fuzzy lexical matching, not a
  semantic model; hybrid combines lexical and vector rankings with RRF.
  Semantic and hybrid metrics remain informational and carry no release
  threshold or quality claim. A real local semantic backend is available
  through the optional `semantic-candle` cargo feature (off by default).
- `hook <session-start|user-prompt-submit>` CLI subcommand — Claude Code hook
  integration, disabled by default. Reads the hook payload from stdin and emits
  the `hookSpecificOutput.additionalContext` contract; nothing is injected
  unless `--enable` is passed. Injected text is redacted (ADR-0009).
- `serve --port <n>` CLI subcommand — loopback HTTP server (random bearer
  token, Host loopback check, embedded Web UI, JSON API).
- MCP tools: `search_sessions`, `get_session_context`, `get_session_resume`, `get_message`, `list_sessions`, `generate_handoff`, `list_providers`, `get_status`, and `doctor` (9 total).
- `list_sessions` Peek Bundle (borrowed from hstry): every session entry
  carries a `peek` object with `first_user_text` / `last_user_text` (≤200
  chars each, char-boundary truncation; null without user messages), capped at
  1 KiB serialized per session with the cap and over-limit truncation guarded
  by tests. Peek bytes are charged to the `max_response_bytes` gate.
- `list_sessions` derived session titles (borrowing list #6): session entries
  carry a `title` string (≤80 chars, char-boundary truncation; omitted when no
  candidate exists) derived by the chain custom title (`title` field) > AI
  summary (`summary` field) > first valid user message. Injected noise is
  filtered at provider parse time, so the first committed user message is the
  first valid one. Titles live in a rebuildable schema v13 `session_titles`
  projection maintained in the same transaction as the session FTS rows, and
  title bytes are charged to the `max_response_bytes` gate like peek bytes.
  The human list renderer shows the title instead of the raw payload preview.
- Parser-semantic version in `sync` unchanged detection (borrowed from
  Recall's parser-version incremental sync): schema v14 adds
  `source_scans.parser_version` (migration default `0`), and the unchanged
  judgment now compares `(len_bytes, fingerprint, parser_version)` against
  the binary's `PARSER_SEMANTIC_VERSION` constant. When parsing semantics
  change (the constant is bumped), sources with unchanged bytes are
  re-parsed once on the next `sync` — targeted backfill, with the reparse
  reason reported through the sync warnings channel — instead of keeping
  stale parsed content until a manual `index rebuild` or a source-file
  change. No full rebuild is required.
- Cross-boundary output redaction (ADR-0009): Robot JSON/JSONL, MCP, HTTP API,
  Handoff Pack, and Web UI redact standalone and prose-embedded secrets
  (AWS keys, GitHub PATs, OpenAI/Anthropic/xAI keys, Bearer tokens, PEM
  private keys, secret-named JSON fields). Human CLI/TUI output stays
  unredacted (ADR-0004).
- Bounded ingestion (RFC-0002 §7): `ingest`/`sync` read every source through
  `ReadOnlySource`/`BoundedLineReader` with per-format caps (JSONL 8 MiB per
  record, JSON-family 32 MiB, SQLite 128 MiB); an oversized source or record
  fails closed (`SourceTooLarge`/`RecordTooLarge`) instead of loading the whole
  file into memory.
- Global `--offline` flag: fails closed on any future network-dependent
  capability (`capability_not_supported`, exit 7); `doctor`/`hook` report the
  flag. The default build carries no HTTP client dependency and the only socket
  is `serve`'s loopback listener, enforced by `tests/network_egress.rs` and a
  `security-audit` CI step.
- `hook` gains `--provider` (repeatable) and `--decay-days` filters, wired into
  the same `SearchFilters` the CLI and MCP use.
- Session metadata search (schema v11 `session_fts`): search by resolved
  provider session id, pair-observed original working directory, or the first
  user request in a session, without indexing absolute source paths.
- `serve` hardening: bounded worker pool, request size limits, Host/Origin
  loopback checks, forwarded-header rejection, a POST CSRF gate, and an
  `/api/projection/search` alias shared with the consistency harness.
- `tui --snapshot-json <query>`: headless structural search projection over the
  same Application path, so the release harness needs no terminal automation.
- 12 additional provider golden fixtures (grok, antigravity, opencode, pi,
  hermes, cursor, kimi, openclaw, qoder, codebuddy, cline, aider): synthetic
  transcript plus `PROVENANCE.md`, pinned canonical output, span round-trip,
  and a read-only checksum regression, alongside the existing Claude/Codex
  golden evidence.
- Seeded randomized property suites for six more provider adapters
  (`kimi-code`, `openclaw`, `qoder`, `tencent-codebuddy`, `cline`, `aider`),
  closing the coverage gap that previously left randomized property tests to
  Claude/Codex. Fixed-seed xorshift64* transcripts assert span/seq/count/
  metadata invariants against independent ground truth; deterministic
  golden-source mutations (truncate/insert/delete/byte-flip, split and
  shuffled lines) must never panic, never mutate the source bytes, never
  report a partial commit, and stay byte-identical across re-parses; and
  `probe` over arbitrary bytes must never panic and must report only the
  adapter's own variant with non-ambiguous confidence
  (`crates/agent-session-grep-provider-*/tests/properties.rs`).
- Resume execution contract: the first run forces a preview acknowledgement
  before any real spawn, the provider binary is preflighted, and a drift test
  keeps the capability matrix and the resume command builder aligned.
- `scripts/evidence/privacy_scan.py`: scans tracked text for personal or
  machine-specific absolute paths, alongside
  `docs/operations/PUBLIC-HISTORY-SCRUB.md` for the history decision.
- `scripts/verify-release.py` expanded to 10 checks (binary/version, sync,
  lexical search, get, context, resume metadata and dry-run, deterministic
  handoff, semantic/hybrid effective modes, hook default-off, provider matrix).
- `scripts/rehearsal/compare_entrypoints.py`: the five-entry-point consistency
  harness now directly compares all five surfaces (CLI, MCP, Robot, Web, TUI)
  for the canonical search operation — Web launches a real loopback `serve`
  process and TUI drives `--snapshot-json`. An unimplemented entry point fails
  the harness instead of being recorded as a skip.
- Optional local semantic backend (`semantic-candle` cargo feature, default
  off): Candle 0.10 + pinned
  `intfloat-multilingual-e5-small@614241f6-candle-f32-meanpool-l2-qpass-v1`
  (384 dims, mean pooling, L2, `query:`/`passage:` prefixes). `model import
  --dir <bundle>` verifies every declared SHA-256 and atomically publishes the
  bundle into the local model cache (never downloads); `model status` reports
  whether the default E5 bundle is imported. Default builds stay
  bigram-hash / lexical-only, and missing weights keep the explicit
  `lexical_fallback` behavior. See `docs/operations/SEMANTIC-MODEL-BUNDLE.md`.
- Handoff packs project authoritative per-message facts: each mainline entry
  now carries `role` and `is_sidechain` (missing facts render `unknown` /
  `false`, never fabricated), and the pack carries the catalog `tool_activity`
  list for its hit messages (`handoff-pack/v1` schema updated).
- TUI search facet controls: `m` cycles the sidechain facet
  (include → main-only → subagent-only) and `k` cycles the tool-kind facet
  (any → file → command → web → query → unknown) with an empty input,
  reissuing the search through the same `SearchFacets` contract as CLI/MCP.
- Context responses (`context` CLI, `get_session_context` MCP) project
  `tool_activities` for the assembled messages via the ContextGraphStore batch
  read; empty when nothing is stored, never fabricated.
- Provider Beta readiness ledger (`docs/product/PROVIDER-BETA-READINESS.md`):
  per-provider local vs external Beta blockers, so no provider is promoted
  from code existence alone.
- Seeded randomized property suites (`tests/properties.rs`) for `grok-build`,
  `antigravity`, `opencode`, `pi`, `hermes`, and `cursor`, mirroring the
  existing claude-code/codex coverage: deterministic xorshift64* corpora pin
  span round-trips, seq/committed self-consistency, parse determinism,
  read-only sources (RFC-0002 §7), probe never-panics on arbitrary bytes, and
  no-panic legal output under seeded mutations of each golden fixture
  (truncate / insert / delete / flip / split / shuffle). The readiness ledger
  gains a `property` column guarded in both directions against each suite's
  existence (`beta_readiness_property_column_matches_properties_test_existence`).
- Resume command matrix extended with authoritative upstream evidence:
  `antigravity` → `agy --conversation <id>` (fast-resume adapter +
  agent-sessions builder), `opencode` → `opencode <directory> --session <id>`
  with the directory positional omitted when unknown (fast-resume adapter;
  cc-switch/agf corroborate the `--session`/`-s` flag), `kimi-code` →
  `kimi --session <id>` (fast-resume adapter, same wire.jsonl source face),
  and `tencent-codebuddy` → `codebuddy --resume <id>` (AgentRecall, same
  `~/.codebuddy/projects` JSONL face). Capability matrix resume columns move
  to Derived for these four; `hermes` (conflicting `--resume`/`--session`/no
  CLI claims across reference projects), `qoder` (no resume evidence), and
  `cursor` (CLI `agent --resume` belongs to a different store.db surface)
  stay Unknown rather than fabricate commands.
- Honest `tool_activity` accounting for the seven providers whose formats
  were reviewed for structured tool-call records: `grok-build` (ACP
  `_meta.bashCommand` meta chunks), `antigravity` (`tool_calls`),
  `qoder` (`tool_use`/`tool_result` record types), and `kimi-code` (loop
  `step`/`tool` events) do carry structured tool records, but none of the
  seven formats carries a durable per-message native id — messages report
  empty native ids, so activities cannot anchor (staging fail-closed drop,
  R5.3); `pi`, `openclaw`, and `tencent-codebuddy` documented format
  knowledge carries no structured tool-call records. All seven stay
  `Unsupported` in the capability matrix, with the reason recorded in the
  Beta readiness ledger and pinned by new golden-corpus drift tests in each
  provider crate.
- Pseudo-user noise filtering in the provider parse layer: `claude-code`
  skips harness-injected user-role records by explicit envelope shape only
  (`<system-reminder>`, `<local-command-caveat>`/`Caveat:`, exact
  `[Request interrupted by user]` markers, empty-arg `<command-name>`
  envelopes, `<local-command-stdout>`/`<local-command-stderr>`,
  `<bash-input>`/`<bash-stdout>`/`<bash-stderr>`,
  `<user-prompt-submit-hook>`, `<task-notification>`, and whole-line
  `[Image: …]` isMeta image references — every rule cites its format
  evidence), and `codex` skips `# AGENTS.md` title and
  `<environment_context>` user injections (cc-switch rollout evidence).
  Filtered records count into `ParseReport.skipped` with a diagnostic and
  never enter the index; command envelopes carrying user arguments stay.
  The twelve formats without such injection shapes gain pinning tests
  asserting verbatim passthrough of noise-shaped user text, so a filter
  borrowed from another format cannot land silently.
- Rank signals for lexical search hits: displayed score is now
  `max(0, RRF × recency_decay − sidechain_penalty + current_repo_boost)`
  with a 30-day exponential half-life (future timestamps clamp to full score)
  and a 0.3 decay floor so old messages are never fully suppressed; sidechain
  hits pay a fixed `0.25/61` score penalty (same relevance ranks them after mainline
  hits) and hits whose session belongs to the repository the command runs in
  gain a fixed `0.5/61` boost (sessiongrep's current-repository preference,
  scaled to RRF with k=60). Penalty and boost are composed
  before the clamp, so a hit clamped to zero cannot be revived by the
  preference; a caller with no derivable repository identity (not in a git
  work tree, no `origin`, or an entry point without working-directory
  semantics) leaves every score bit-identical. Constants live in one module
  (`application::ranking`) and every parameter is pinned by unit tests;
  ranking uses the injected application clock at the first search request;
  subsequent pages retain that scoring time and original 15-minute expiry
  (tests inject a fixed clock, and `ASG_CURRENT_REPO` fixes the repository signal for
  end-to-end tests). Applies to pure lexical retrieval (including lexical
  fallback) only — semantic hits and hybrid RRF fusion are unchanged.
- CJK single-character query recall: the FTS token stream now also carries a
  unigram for every Han character alongside the ADR-0007 bigrams
  (`application::cjk::fts_tokens_cjk`, shared by the index and query sides),
  so single-character queries such as `search 了` match sentences containing
  the character instead of returning nothing. Bigram recall for two-character
  and longer queries is unchanged; worst-case token growth over raw CJK text
  is about 4x (ADR-0007 §后果 updated). Existing databases pick up the new
  tokens via `index rebuild` (no schema change). `bigram_cjk` stays bigram-
  only and remains the guidance evidence source.

### Changed

- The public-facing security and readiness documents now state two limits they
  previously glossed over. `SECURITY.md` records that key-name redaction covers
  string values only (numbers/booleans under a secret-looking key pass through —
  `handoff-pack/v1`'s integer `max_tokens`/`used_tokens` were being emitted as
  the string `"[redacted]"`), and that absolute paths are not secrets to the
  ruleset: `original_working_directory` crosses machine boundaries verbatim
  because `resume` needs it, while `source_path`/`transcript_path` are omitted
  from that shape by design. `THREAT-MODEL.md` §7 no longer claims the
  data-root-locking spike "confirmed the lease does not support NFS" — the spike
  says network filesystems were *not verified* — and both remaining open
  decisions (path privacy mode, network data-root policy) now carry their fact
  basis and a recommended ruling for the owner to sign (§7.1/§7.2).
  `README.md` corrects three claims that did not survive checking: "every hit
  carries a source span" (four of fourteen adapters honestly report none), "CJK
  bigram" tokenization (unigrams + bigrams since the v17 projection), and the
  Kimi format cell now names `turn.prompt`/`turn.steer`. The owner release
  checklist was re-verified against the current tree: verify-release 10/10,
  privacy scan 0, `cargo deny` all ok, public-tree export clean, and the last
  three stale CLI `main.rs` references from the lib split repointed.

- Tool activity extraction now follows the record shapes real `claude-code` and
  `codex` transcripts write (structure census over local corpora: record types,
  tool names and argument key names only, never content). `codex` registers
  `function_call` (previously ignored — 88% of observed tool calls) alongside
  `custom_tool_call`, pairs both `function_call_output` and
  `custom_tool_call_output` by `call_id` (12805/12805 observed outputs pair, 0
  orphans; previously the two halves were crossed so nothing ever paired and
  status stayed `unknown`), reads the string `input` that `custom_tool_call`
  actually carries instead of an absent `arguments` object, and resolves an
  `apply_patch` envelope to the first `*** {Add,Update,Delete} File:` path
  instead of storing patch text. The kind closed set gained the names the
  census found (`PowerShell`, `shell_command`, `exec_command`, `apply_patch`,
  `Agent`, `spawn_agent`, `web_fetch`, `web_search`, `view_image`); everything
  outside it — MCP tools, orchestration/plan tools, user plugins — still fails
  closed to `kind = Unknown` with no target. Codex tool outputs carry no
  failure marker in any observed record, so status stays success-or-unknown and
  is never inferred from output text. `TOOL_ACTIVITY_TARGET_MAX_CHARS` moved to
  ports as the single owner of the 512-character target bound.
- Claude Code `tool_use` blocks now render as `Name(target)` summaries in the
  canonical message projection (idea from cc-switch's `extract_text_from_item`,
  MIT; implementation is our own). Claude Code stores tool calls inside
  assistant messages and those blocks have no `text` field, so 2610 of 4226
  observed assistant messages projected to an empty body — indexed, counted as
  committed, and matchable by no query. The summary makes "which tool touched
  which file" searchable. Only provider-recorded strings are used, under a
  fixed template, bounded by the same target cap as the store, so a body and
  its stored activity target agree verbatim; the catalog payload still holds
  the provider record in full and spans still point at source bytes
  (ADR-0004/THREAT-MODEL: the catalog never rewrites source text — this is the
  canonical projection, which already canonicalizes local-command envelopes).
  Those pinned canonicalizations keep priority over summaries.
- Message FTS body retention (borrowing list #3, ctx text-retention policy):
  a message's searchable projection is now bounded to 16 000 characters
  (`application::retention::MESSAGE_FTS_MAX_CHARS`, char-boundary truncation)
  at the index write paths, the payload-reprojection path
  (`searchable_text` — rebuild/merge/put), and the ingest entry construction.
  The catalog payload keeps the full provider text (ADR-0004/THREAT-MODEL:
  the catalog never rewrites source text), so `get-message` and context views
  are unchanged; only the FTS index volume is bounded. The same cap applies
  on every path so current-detection compares the same bounded text and
  idempotent re-sync still reports no change. Existing databases converge
  automatically: an oversized row is rewritten (bounded) on its next sync;
  `index rebuild` re-projects the whole index from the catalog.

### Fixed

- Live OpenCode/Cursor SQLite ingestion reads committed WAL state through
  bounded read-only backups and preserves distinct sessions and resume claims.
  Parser semantic version 2 reparses prior scans. SQL failures abort ingestion;
  malformed role records count as skipped and cannot cause tombstones.
  Private parser databases now clean their WAL/SHM files after successful
  reads and errors, with connection handles closed before unlinking.
- Read commands no longer create or migrate catalogs. Stale schemas require
  explicit writer-leased maintenance; no-op writes still validate every fact.
- Semantic/hybrid search applies metadata, facet and visibility filters before
  pagination, propagates readiness errors, rejects non-finite vectors and uses
  the shared semantic application path in MCP. Provider filters cover all 14
  implemented providers; Web declares and validates its full search parameter set.
- The embedded Web client exposes the supported search filters, invalidates
  pagination when inputs change, and prevents obsolete search/context/preview
  responses from overwriting current state. Loading/error feedback, token
  rotation, bilingual results and responsive layout retain offline deployment.
- Message/session FTS ranks now merge by RRF k=60 with canonical wire-ID ties.
  Search cursors bind mode, model, vector and ranking context, retain first-page
  scoring time and never refresh their original expiry; old search cursors
  fail explicitly. Semantic top-k memory and metadata exclusion SQL are bounded;
  embedding rebuild uses atomic keyset batches with complete failure rollback.
- Unicode-safe secret redaction, checked native message/parent IDs, valid calendar
  dates and checked time arithmetic prevent panics and identity collisions.
  Hook budget detection/truncation uses the same character unit; Grok rewind
  indices no longer truncate on 32-bit targets.
- Updated Ratatui to 0.30.2 and Crossterm to 0.29, removing both lru unsound
  advisories. One `paste` unmaintained warning remains in the optional semantic
  dependency tree; no advisory suppression was added.
- Added explicit CLI-only installation relocation. Schema v18 persists opaque
  installation namespaces, current/retired locations, source bindings and
  relocation receipts; preview is read-only, apply requires a fresh plan,
  writer lease and verified SQLite backup. Relocation updates every live source
  locator atomically while preserving canonical Session/Message/Document/
  Placement IDs, resume observations, usage and tool activity. Retired aliases
  default to 90 days (1..365), never expire canonical IDs, and never silently
  reactivate an old source root.

- **`sync` could not finish while any coding agent was running.** Every source
  was staged, then every snapshot verified, then one commit ran; the
  verification loop propagated the first `SnapshotChanged` with `?`, so a single
  file that grew during the scan discarded the entire run — nothing committed
  for any source. That is the normal case, not an edge case: the agent is
  appending to its own transcript, often the very session the user is typing in.
  Measured against a local 170k-entity library, `sync --discover` failed every
  attempt with exit 5 while Claude Code was open, leaving the catalog untouched.
  A drifted source is now **deferred** — dropped from the commit batch, reported
  through a per-source diagnostic and a new `deferred` count, with its
  previously indexed content left exactly as it was — and every other source
  commits. Not a byte of a deferred source is written, so a torn snapshot
  remains impossible; `emitted` excludes their staged messages so
  `INV-NO-PARSE-LOSS` stays exact. Only `SnapshotChanged` defers: a genuine I/O
  failure still aborts, and `ingest` of a single source still reports exit 5
  because no other source can carry the run.

- **The two message-conflict refusals were indistinguishable.** A stored payload
  that is not canonical JSON and two sources that disagree about a stable field
  produced the same sentence, which the CLI then masks into `catalog_error`
  ("database internal error", remedy: check the `--db` path). The two causes
  need opposite remedies, so a real conflict on a real library could not be
  diagnosed even with `ASG_DEBUG_ERRORS=1`. The field-mismatch refusal now names
  the differing key and the non-canonical one says so. Neither names an entity:
  a provider native id is adopted verbatim into the wire id, so ids are
  untrusted content in an error string.

- **One write open could delete the entire repo dimension and mark it
  converged.** The index-projection self-heal inside `open_for_write` called the
  same whole-store reprojection as `index rebuild`, which empties
  `session_repo_slugs` and re-derives every row from the injected
  `RepoSlugResolver`. Self-heal runs *before* the composition root can inject
  that resolver, so it re-derived from nothing, then stamped
  `index_projection_version` current in the same transaction. After that,
  `search --repo` returned zero hits and `status` reported no repositories,
  with no signal that anything had been lost. The projection is the only one
  that cannot be rebuilt from the catalog — a slug exists only as a live probe
  of the local git checkout, since no absolute path is ever stored — so
  "reproject from the authoritative catalog" has no authority over it. The two
  callers are now distinct: explicit `index rebuild` re-derives, self-heal
  preserves (it never changes the session set, so it cannot orphan a row) while
  still sweeping rows whose session has left the catalog. A slug-rule change is
  therefore converged by an explicit `index rebuild`, which is now stated in
  `docs/operations/rebuild-and-migration-runbook.md`.

- **Ten defects in the embedded web UI**, each now pinned by a guard that fails
  on the pre-fix markup: pasting a fresh `…/#token=…` into an already-open tab
  did nothing (a fragment-only change is a same-document navigation, so the
  script never re-ran — which is exactly what the gate's own error text tells
  you to do after the token rotates); a token the server had already refused
  stayed in `localStorage`, so every reload painted the authenticated shell for
  one round-trip before falling back to the gate; the hit counter reported the
  last page instead of everything loaded (three pages of two hits read "2");
  switching language left the page half-translated, since `applyI18n()` only
  rewrites `[data-i18n]` markup while the status line, hit cards, context title
  and per-message buttons come from `t()` at render time; a resume preview
  stayed on screen after another session was opened, attributing the wrong
  `--resume` command to it; closing the context pane left the previous hit
  highlighted; the filter controls needed 308px inside a 248px sidebar and the
  page-size input was sliced at the edge; one unbreakable run — an absolute
  path, URL or hash — stretched a message to 3200px and scrolled the whole list
  sideways; `frame-ancestors` logged a CSP error on every load because it is
  ignored in a meta-delivered policy (the HTTP header already carries it); and
  with no icon declared the browser probed `/favicon.ico`, which is not the UI
  page and so answered 401 every load.

- **A resume preview whose path ended in `\` could not be run.**
  `quote_preview_token` rejected the characters that expand inside double
  quotes but not a trailing backslash: quoted, `"C:\ws\"` ends in `\"`, a
  literal quote in both POSIX shells and Windows argv parsing, so the closing
  quote never closed and `&& claude --resume …` was swallowed into the
  directory argument; bare, POSIX read it as a line continuation. A trailing
  separator is an ordinary way to write a Windows path. Only the trailing
  position is refused, so ordinary Windows paths still preview.

- **One non-UTF-8 byte on the MCP server's stdin killed the whole session.**
  `serve` read frames with `BufRead::lines()`, which yields `Err` for a line
  that is not valid UTF-8; the `?` turned that into a `source_io` failure and
  the process exited 5. The request on the bad line and *every request after
  it* went unanswered — the client sees a hang, not an error. Verified against
  the release binary: `{"jsonrpc":"2.0","id":2,"method":"ping","x":"<0xFF
  0xFE>"}` followed by a valid `ping` for id 3 produced zero response frames
  and exit 5. A byte that is not UTF-8 is a malformed frame, not an I/O
  failure: the reader now takes bytes with `read_until(b'\n')`, answers the
  offending line with JSON-RPC `-32700`, and keeps serving. Genuine stdin I/O
  errors still surface as `source_io`.

- **Declared MCP input-schema bounds were not enforced at runtime.**
  `search_sessions`/`generate_handoff` published `providers.maxItems: 2` and
  nothing checked it: `providers: ["claude","codex","claude-code","claude",
  "codex"]` was accepted. The declared `2` was also tighter than the three
  spellings the same schema's `enum` accepts, so a client that named every
  legal value was violating a bound the server never applied. `tool_name` went
  the other way — the only string parameter with no `maxLength` at all and no
  runtime cap, so a 100 KB value was accepted and echoed back verbatim in
  `data.facets.tool_name`. Both directions are a schema that lies to an AI
  client that cannot see the code. The accepted provider values now live in one
  `PROVIDER_FILTER_VALUES` constant that feeds the schema `enum`, the schema
  `maxItems`, and the runtime length check; `tool_name` declares and enforces a
  128-character bound. A regression test asserts each declared bound rejects
  `bound + 1` at runtime and that every declared `enum` value is really
  accepted.

- **The MCP `doctor` tool answered with strictly less than the CLI `doctor`.**
  Both sides hand-wrote their own `json!`, and the MCP copy was missing six
  fields: `offline`, `semantic_feature`, `tool_activity_storage`,
  `usage_storage`, `orphaned_usage_events`, and `orphaned_usage_memberships`.
  An AI agent asking "why did semantic search fall back to lexical?" or "why is
  usage empty?" through MCP could not see the answer that the same command
  gives on the CLI. The release consistency harness compares exactly one
  operation (`search`), so no test ever put the two `doctor` projections side
  by side. Both entry points now project through one
  `doctor_store_data(store, offline)`; the MCP server takes the global
  `--offline` intent so it reports that field honestly too. A new e2e test
  compares the MCP `doctor` data against the real CLI `--robot doctor`
  envelope field for field, rather than against a hand-copied list.

- **`SECURITY.md` described `--offline` as an active control.** It read as
  though the flag rejects network-requiring capabilities, but no shipped
  capability requires the network (`NETWORK_REQUIRING_SUBCOMMANDS` is empty), so
  the flag rejects nothing today and only changes the `offline` field that
  `doctor` and `hook` report — which is what `--help` already said. The policy
  now says so, and its absolute-path scope limit names `config paths` alongside
  `original_working_directory` instead of implying the working directory is the
  only verbatim-path route across a machine boundary.

- **Cross-boundary redaction only masked the first sixteen secrets in a value.**
  The shared span replacer stopped after 16 substitutions per string, so span 17
  onward was emitted verbatim. One transcript message holding a pasted `.env`
  dump with more than sixteen credentials therefore crossed *every* machine
  boundary in the clear — Robot JSON `search`/`context`/`get`/`show`/`list`, MCP
  `content` and `structuredContent`, the Web `/api/*` bodies, and the injected
  hook context — while `redaction.status` still reported `applied`, so the
  envelope claimed the value had been cleaned. The cap existed only because the
  old implementation called `String::replace_range` once per span, which is
  quadratic when secrets are dense; the replacer now accumulates into a single
  output buffer, which is linear, so the cap could go without adding cost.
  Reproduced with a 40-span synthetic dump and a mixed-shape variant, pinned in
  both the ports engine and the CLI JSON-tree walker.

- **The resume dry-run preview let a transcript inject shell commands.** The
  preview string was built by raw interpolation of `(cd {dir} && {binary}
  {args})`, and both the recorded working directory and the provider session id
  come from a provider transcript — untrusted input per `THREAT-MODEL` §2. A
  session whose recorded `cwd` ended in `...\ws" && <command> && cd "...`
  rendered as a preview that runs `<command>` first, and that string is exactly
  what the human preview invites an operator to copy and what an MCP/Robot
  client may hand to a shell. Preview tokens are now quoted when they need it,
  and the whole string is withheld (`command: null`, with the human renderer
  saying why) when a token carries a character that can still escape or expand
  inside double quotes in cmd.exe, PowerShell or a POSIX shell — no single
  quoting style is safe across all three, so refusing beats emitting something
  plausible. Ordinary paths with spaces now preview correctly instead of
  splitting. Execution was never affected: `resume --yes` spawns argv with
  `current_dir` and never goes through a shell.

- **MCP tool results redacted secrets but never said so.** Every successful
  `tools/call` result runs the payload through cross-boundary redaction
  (ADR-0009), and `handle_tools_call` threw the resulting `RedactionStatus`
  away: `structuredContent` carried only `{outcome, data, warnings, page}`
  while the Robot envelope for the same operation carried a `redaction` block.
  An AI client that received `"text": "leaky [redacted:api_key] here"` could
  not tell whether the server had masked a secret or the transcript literally
  said that, and had no `redacted_count` to reason about how much was removed —
  the exact failure mode MCP exists to avoid. The tool payload now carries the
  same `redaction` block as the Robot envelope (`mode`, `status`,
  `ruleset_version`, `redacted_count`, `audit_id`), built by one shared
  `protocol::redaction_block` so the two boundaries cannot drift, and the
  status is attached after redaction so it is not itself rescanned. This was
  a required part of the privacy-hooks design ("attaches `redaction` to
  `structuredContent`") that was never implemented; no test asserted the key
  set, so the whole suite stayed green.

- **Lexical search pages silently duplicated hits and hid the strongest one**
  (rank-window pagination). After the rank-signals wave, the fetch window was
  `offset + page + 1` — but re-ranking sorts the whole window, so the pinned
  ordering depended on which page you asked for. Page 1 ranked a small window's
  top slice; page 2 ranked a larger window where deep-bm25 items with strong
  recency could leapfrog what page 1 had already shown. Concatenated pages
  could repeat a hit and never show the true top hit at all, with exit code 0
  throughout. Found by dogfooding against a real index; reproduced with a
  4-hit fixture whose recency order is the reverse of its index order (pages
  returned `[hit2, hit1, hit1, hit0]` against a truth of
  `[hit3, hit2, hit1, hit0]`). Re-ranked paths (pure lexical, plus
  semantic/hybrid degraded to lexical fallback) now fetch one fixed
  `RANK_SCAN_WINDOW` (512; ×16 for `--group-by-session`) independent of the
  offset, so every page ranks the same set and slices one total order; paging
  past the window ends with `has_more=false` — a ranking horizon, not a
  defect. Semantic/hybrid paths keep the offset-based over-fetch because
  their order is a stable prefix of the retrieval order. The window-shape
  predicate is computed once before the fetch and reused as the rank decision,
  so the two cannot drift.

- **`serve`'s slowloris-isolation test no longer asserts a wall-clock budget.**
  `integration_slowloris_does_not_block_a_fast_get` measured that a fast `GET`
  finished within 250 ms while a partial-header client was parked on the pool.
  That budget measures how loaded the host is, not whether the server
  serialises: the test passed 5/5 in isolation and failed inside a full
  `cargo test --workspace` run on a busy machine, which is exactly how it would
  flake on a shared CI runner. The property is now expressed structurally — the
  server's read timeout is set far beyond the request so the parked connection
  provably cannot be reaped first, meaning a `200` can only come from
  concurrent service, and a server that serialised would stall past the
  client's own read timeout and fail loudly. The reaping half moved to
  `integration_stalled_headers_are_answered_408`, which asserts the `408` with
  no timing assertion at all. Server behaviour is unchanged.

- **Silently wrong search results on stores built by an older binary**
  (index-projection versioning, schema v17). The FTS token transform is a
  contract between index time and query time; when it changed (pure CJK
  bigrams → unigram + bigram) nothing invalidated the tokens already on disk,
  and `PARSER_SEMANTIC_VERSION` does not cover this axis — it only triggers a
  re-parse when *parse* semantics change. Measured on a real 170,468-entity
  library (generation 9) built by the previous binary: MCP `search_sessions`
  returned **0 hits** for `配置备份` and `备份` while `clippy` matched and
  scored normally. An error would have been visible; a partially empty hit set
  was not. Now: `INDEX_PROJECTION_VERSION` is persisted as the store-level
  `store_metadata.index_projection_version`; write opens (`sync`/`ingest`/
  `index`) reproject from the authoritative catalog automatically (no
  re-parse — catalog payloads are authoritative for content) and advance the
  generation once; read-only paths fail closed with `schema_incompatible`
  (exit 9) naming `index rebuild` instead of returning a wrong hit set; and
  `doctor` reports `index_projection_version` /
  `index_projection_expected` / `index_projection_stale`. The version's
  contract covers every projection input — CJK tokenization,
  `MESSAGE_FTS_MAX_CHARS` retention truncation, `searchable_text`, the
  `session_fts` field set, and the `session_titles` / `session_repo_slugs`
  derivation rules (all reprojected by the same rebuild). The v17 migration
  stamps from an observable fact, so a fresh data root is never reported stale
  and never churns a rebuild on first open. `catalog`, `list`, and `get` are
  unaffected: the catalog is authoritative and the projection is derived.
  Measured on that library: v15 → v17 migration 0.19 s, one whole-store
  reprojection of 170,468 entities ≈ 140 s, after which `配置备份` and `备份`
  both recall again.
- Message edge relation classification (session-tree lineage, borrowed from
  hstry's `fork_type` three-way classification): a sidechain message's parent
  edge is now stored as `subagent` instead of `reply`. Only the claude-code
  format carries a provable edge type (`isSidechain` = subagent/branch flag),
  so this is the honest subset — fork/retry/continuation have no explicit
  format field and keep `reply` rather than being guessed. Edge relations are
  deterministic and re-derived on re-ingest, so existing databases converge
  on their next sync.
- serve query-string routing: `/api/search?q=...` no longer 404s.
- Smoke scripts assert the actual 9 MCP tools (was 7 after the provider wave;
  `generate_handoff` brought it to 9).
- `verify-release.py` runs with `--db` and a committed gate fixture.
- Redaction now covers secrets embedded inside prose (previously only
  whole-string secrets were matched).
- Error output at the Robot/JSON boundary now follows the same redaction
  discipline as success envelopes: error messages and details go through the
  shared redaction engine, and `ProviderError::Io` OS text (which can embed
  real absolute transcript paths on Windows) is masked at conversion, like
  `PortError::SourceIo`. MCP error frames share the same masking.
- The entry-point consistency e2e test skips (instead of failing the suite)
  when no Python interpreter is available.
- CI now runs the `semantic-candle` feature test suite, so that module is
  covered by the quality gate.

### Planned for 0.1.0

- First public release: CLI, Robot JSON protocol, MCP server, TUI, and Web UI
  adapters sharing one Application ADT. Full cross-entry release rehearsal is
  still required before publication.
- Session search over the implemented provider set (lexical FTS5 plus ranked
  fuzzy-lexical retrieval), resume metadata extraction, and handoff packs.
- Installer scripts for Windows (PowerShell) and Unix (Bash), release
  rehearsal automation, and an evidence-backed open-source gate manifest.
- Core Beta evidence harness: lexical recall at 10 = 1.00 and parse loss =
  0.00 on the committed synthetic gate fixture.
