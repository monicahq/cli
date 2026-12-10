# Tasks: Monica CLI (MVP)

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/commands.md](contracts/commands.md). Paths starting `../monica/` are in `monicahq/monica`; the others are in this repository. Tests are required by both constitutions and sit next to the code they prove.

## Phase 1: Setup

- [x] T001 Amend the constitution to 2.0.0 (exit codes, vault in the configuration, no write retries, live tests, release targets), in .specify/memory/constitution.md
- [x] T002 [P] Retry only `GET`, `--limit` and `--all` beside `--page`, not found is 5, scopes for every MVP group, in .claude/CLAUDE.md
- [x] T003 Add the runtime and test crates of research.md "Crates" with `default-features = false`, in Cargo.toml, and pass `cargo deny check`
- [x] T004 [P] Create the module tree of plan.md (`src/api`, `src/commands`, `src/config`, `src/output`, `src/error.rs`) with licence notices, in src/

## Phase 2: Foundational

- [x] T005 Confirm monicahq/monica#8182 is merged: a change made with a key is logged with source `api` and the key name, and the response carries `X-Request-Id` (G1)
- [x] T006 Skip `TrimStrings` for the requests that create or update a knowledge note only (web and API, matched by method and path, never by the field name `body`, which 19 controllers share), in ../monica/bootstrap/app.php, and give the MCP adapter's request its route so the same rule reaches the note tools, in ../monica/app/Mcp/Tools/MirrorsAnApiCapability.php (G2)
- [x] T007 Prove a note body keeps its surrounding whitespace through the API, the web form and an MCP tool, and that another `body` field (a group note) is still trimmed, in ../monica/tests/Feature/Controllers/ and ../monica/tests/Unit/Mcp/ (G2)
- [x] T008 Add the changelog entry and the API changelog note for the untrimmed note body, in ../monica/changelog/ and ../monica/resources/docs/api-changelog/ (G2)
- [x] T009 Run the `definition-of-done` skill and open the Monica pull request for T006 to T008 (monicahq/monica#8183)
- [x] T010 [P] Write the error enum with its exit code mapping (research R1) and `Display` from the catalogue, in src/error.rs
- [x] T011 [P] Write the string catalogue, in src/output/messages.rs
- [x] T012 [P] Neutralise control characters and escape sequences in API values, with unit tests, in src/output/sanitize.rs
- [x] T013 Write the HTTP client (rustls, platform roots, no redirects, timeouts, 32 MiB cap, user agent, `GET` retries, `without_url`, `X-Request-Id` read from every response), in src/api/client.rs
- [x] T014 Add paging (`--page`, `--limit`, `--all` streaming per research R4) to the client, in src/api/client.rs
- [x] T015 Prove requests, retries (a 503 `GET` retried, a 503 write not), refusal of redirects, the status to error mapping and `X-Request-Id` in `--verbose` and 5xx errors, against `wiremock`, in src/api/client.rs tests
- [ ] T016 [P] Write `Patch<T>` and the identifier newtypes, in src/api/types.rs (`VaultId` written; `Patch<T>` comes with the first update command, in US2)
- [x] T017 [P] Write profile loading, URL validation, environment resolution and atomic 0600 writes, in src/config/profile.rs
- [x] T018 [P] Write the keychain trait with the three platform stores and the mock store, in src/config/keychain.rs
- [x] T019 Write the global options (`--json`, `--profile`, `--vault`, `--no-interaction`, `--quiet`, `--verbose`) and the context resolving them, in src/cli/mod.rs
- [x] T020 [P] Write table, record and JSON rendering (lone `data` removed, `--all` array, error document on stderr), honouring `NO_COLOR` and 80 columns, with `insta` snapshots, in src/output/
- [x] T021 Map errors to exit codes, handle broken pipe and Ctrl+C, in src/main.rs
- [ ] T022 [P] Write the `--input <file>|-` reader that refuses flags beside it, in src/cli/input.rs
- [ ] T023 [P] Write the confirmation helper (`--yes`, refusal without a terminal), in src/cli/confirm.rs

## Phase 3: User Story 1, sign in and pick a vault (P1)

- [x] T024 [US1] `auth login` (cloud or self hosted, masked prompt, `GET /me`, keychain), in src/commands/auth/login.rs
- [x] T025 [P] [US1] `auth logout` and `auth status`, in src/commands/auth/
- [x] T026 [P] [US1] `profiles list` and `profiles switch`, in src/commands/profiles/
- [x] T027 [P] [US1] `vaults list`, `vaults show`, `vaults use`, with src/api/vaults.rs, in src/commands/vaults/
- [x] T028 [US1] Binary tests: invalid key exits 3, missing vault exits 2, profile isolation, key never in stdout or stderr, in tests/auth.rs and tests/vaults.rs

## Phase 4: User Story 2, contacts and relationships (P1)

- [ ] T029 [P] [US2] Contact API types and calls, in src/api/contacts.rs
- [ ] T030 [US2] `contacts list`, `search`, `show`, in src/commands/contacts/
- [ ] T031 [US2] `contacts create`, `update`, `pages`, `sections update` with `--input`, in src/commands/contacts/
- [ ] T032 [P] [US2] Relationship API types and calls, in src/api/relationships.rs
- [ ] T033 [US2] `relationships types list`, `list`, `create`, `delete`, in src/commands/relationships/
- [ ] T034 [US2] Binary tests: ambiguous search, 422 exits 6 with fields, null against omitted, delete without `--yes` exits 2, in tests/contacts.rs and tests/relationships.rs

## Phase 5: User Story 3, knowledge notes (P2)

- [ ] T035 [P] [US3] Knowledge API types and calls, in src/api/knowledge.rs
- [ ] T036 [US3] `knowledge folders list|create` and `knowledge notes list|search|show|create|update` with `--file` and `--stdin`, in src/commands/knowledge/
- [ ] T037 [US3] Binary test: a note with front matter, tables, non ASCII and trailing whitespace is sent and printed byte for byte, in tests/knowledge.rs

## Phase 6: User Story 4, life events, reminders, keep in touch (P2)

- [ ] T038 [P] [US4] Life event API types and calls, in src/api/life_events.rs
- [ ] T039 [US4] `life-events types list|fields`, `list`, `show`, `create`, `update`, in src/commands/life_events/
- [ ] T040 [P] [US4] Reminder API types and calls, in src/api/reminders.rs
- [ ] T041 [US4] `reminders list [--upcoming --days]`, `create`, `update`, in src/commands/reminders/
- [ ] T042 [P] [US4] Keep in touch API types and calls, in src/api/keep_in_touch.rs
- [ ] T043 [US4] `keep-in-touch list` and `snooze`, in src/commands/keep_in_touch/
- [ ] T044 [US4] Binary tests for the three groups, in tests/life_events.rs, tests/reminders.rs, tests/keep_in_touch.rs

## Phase 7: User Story 5, agents and scripts (P2)

- [ ] T045 [US5] Binary test running every command with `--no-interaction --json` and no terminal, parsing stdout, in tests/non_interactive.rs
- [ ] T046 [P] [US5] Binary test of `--all` over 10,000 records served by `wiremock`, memory flat, in tests/paging.rs
- [ ] T047 [P] [US5] Scan of stdout, stderr and the configuration directory for the test key across the suite, in tests/secrets.rs
- [ ] T048 [US5] Write SKILL.md covering every topic of spec FR-018 and the advice to use a key dedicated to the CLI (research R16), in SKILL.md

## Phase 8: Polish and distribution

- [ ] T049 [P] `completions <shell>` for bash, zsh and fish, in src/commands/completions.rs
- [ ] T050 [P] cargo-dist release workflow for the five targets, checksums, attestations and the Homebrew formula, in dist-workspace.toml and .github/workflows/release.yml
- [ ] T051 [P] README and CONTRIBUTING with installation, sign in with a dedicated key, where the CLI's requests appear in Monica's integration activity, and every command, in README.md and CONTRIBUTING.md
- [ ] T052 Run the CLI done checks (fmt, clippy, nextest, doc tests, deny, reuse, llvm-cov, mutants), then `/security-review`
- [ ] T053 [P] Opt in live tests (`#[ignore]`, `MONICA_LIVE_URL`) for sign in, a contact round trip and a note round trip, in tests/live/
- [ ] T054 Run quickstart.md and the live tests against a real instance carrying monicahq/monica#8182 and the Monica pull request of T009

## Dependencies

- T001 to T004 before everything in this repository. T005 to T009 are independent of the CLI and only gate T054; T005 waits on #8182.
- T010 to T023 before every story. T013 before T014 and T015. T019 before T021.
- US1 (T024 to T028) before US2 to US5, which then run in any order or in parallel.
- T045 to T047 after every story's commands exist. T048 to T054 last.
