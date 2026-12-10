# Research: Monica CLI (MVP)

Facts about the API come from `../monica/routes/api.php` and `../monica/app/Http/Controllers/Api`, read on 2026-12-10. Every path below is under `/api/v1`.

## Gaps in Monica (closed in `../monica` before the CLI depends on them)

| # | Gap | Evidence | Change in `monica` |
| --- | --- | --- | --- |
| G1 | A change made with an API key is logged with source `web` and no key | `app/Jobs/LogUserAction.php:60` defaults to `Web`; only MCP, DAV and imports set `log_source` | Closed by monicahq/monica#8182: `RecordApiCall` records every REST request in the integration activity, sets the source to `api` with the key name, and links each log entry to its request |
| G2 | A note body loses its leading and trailing whitespace | the global `TrimStrings` middleware has no exception (`bootstrap/app.php`) | Skip trimming for the note create and update requests only, on the web, the API and MCP, so FR-011 and SC-005 hold. Excluding the field name `body` would also stop trimming in 19 other controllers |
| G3 | A contact cannot be created with its field values | `POST /vaults/{v}/contacts` takes names only; fields go through `PUT .../sections/{section}` | None for the MVP. The CLI exposes the two calls as two commands rather than orchestrating them |
| G4 | No date range on the vault reminder list | `VaultReminderController.php:31` filters on `about` only | None. Upcoming reminders come from `GET /vaults/{v}/reminder-occurrences?category=upcoming&days=N` |

G1 is closed by monicahq/monica#8182, prerequisite to SC-007. G2 is a separate pull request, prerequisite to SC-005.

## Decisions

- **R1 Exit codes.** Nine codes, as the brief asks and constitution 2.0.0, principle V, now fixes. Mapping: 401 → 3, 403 → 4, 404 → 5, 422 → 6, 429 → 8, other 4xx → 1, 5xx and network → 7, redirect → 7, usage → 2.
- **R2 Profile holds a default vault.** Constitution 2.0.0, principle VII, allows vault identifiers in the configuration; they are not personal data.
- **R3 Retries.** Only `GET` is retried (429, 502, 503, 504, at most three times, honouring `Retry-After`). The brief forbids retrying writes without an idempotency key, which the API lacks; principle VI and `.claude/CLAUDE.md` now say so.
- **R4 Paging.** `--page` and `--limit` map to `page` and `per_page`; the server clamps to 100. `--all` walks pages until `page × per_page ≥ total`, printing each page as it arrives. Endpoints answering without `meta` (knowledge folders, notes, search; life event type fields) take none of the three flags.
- **R5 JSON output.** The API body unchanged, a lone `data` wrapper removed (principle V). With `--all`, a JSON array of the records, written item by item so memory stays flat.
- **R6 Key storage.** `keyring-core` 1.x with `apple-native-keyring-store`, `windows-native-keyring-store` and `zbus-secret-service-keyring-store` (pure Rust, no libdbus). `keyring` 4 itself tells applications to depend on these; the constitution's "keyring" names that family. Entry: service `monica-cli`, user = instance origin. Unit tests use `keyring_core::mock`; binary tests authenticate with `MONICA_API_KEY`.
- **R7 HTTP.** `reqwest` 0.13 (rustls by default) with the platform certificate store, `redirect::Policy::none()`, connect and total timeouts, 32 MiB body cap, `User-Agent: monica-cli/<version>`, `tokio` current thread. Errors pass through `without_url()`.
- **R8 Key check.** Sign in calls `GET /me`; a 401 stores nothing.
- **R9 Contacts.** `search` uses `GET /vaults/{v}/contacts?query=` (paged, contacts only), not the mixed vault search. Custom fields: `contacts pages <id>` reads section and field ids, `contacts sections update <id> <section> --input` writes them. Name changes go to `PUT .../name`.
- **R10 Life events.** Flags follow the API names; `--description` is an alias of `--narrative`, `--date` of `--happened-on`, `--contact` (repeatable, first is the subject) fills `participants`.
- **R11 Reminders and relationships** live under a contact, so `update` and `delete` take `--contact`. Reminder `--cadence` is once, weekly, monthly or yearly.
- **R12 Keep in touch.** `list --view needs_attention|upcoming|all`; `snooze <contact> --until <date>`, the date being required by the API.
- **R13 Distribution.** `cargo-dist` 0.34 builds the five targets from a tag, publishes SHA-256 checksums, GitHub attestations and a formula to `monicahq/homebrew-tap`. Completions come from `clap_complete` through `monica completions <shell>`, also shipped in each archive.
- **R14 Strings.** One catalogue module, `src/output/messages.rs`, English only for the MVP.
- **R15 Request identifier.** Since #8182, every response carries `X-Request-Id`, the id of its entry in the integration activity. `--verbose` prints it beside method, path, status and duration, and a 5xx error names it so the request can be found. It is not personal data. A 503 can now mean the activity could not be recorded; the request did not run, so a `GET` is retried and anything else exits with 7.
- **R16 One key for the CLI.** The activity names a request by its key, not by its client. README and SKILL.md advise a key used by the CLI alone, named for example "Monica CLI", so its activity is not mixed with another tool's. Listing the activity (`GET /integration-calls`) is left out of the MVP.

## Crates (versions current on crates.io, 2026-12-10)

`clap` 4.6, `clap_complete` 4.6, `reqwest` 0.13, `tokio` 1.54, `serde`/`serde_json` 1, `thiserror` 2, `secrecy`, `keyring-core` 1.1 and the three stores above, `comfy-table` 8, `dialoguer` 0.12, `indicatif` 0.18, `toml`, `url`, `directories`. Tests: `assert_cmd` 2, `wiremock` 0.6, `insta`, `tempfile`. Rejected: `anyhow` (forbidden by the CLI rules), `keyring` with its `cli` feature (pulls every store), `native-tls` (banned in `deny.toml`).
