<!--
Sync Impact Report
Version change: 1.2.0 -> 2.0.0
Rationale: aligned with the MVP brief (specs/001-monica-cli). The meaning of the exit codes changes,
so MAJOR.

Modified: IV (opt in live tests), V (nine exit codes, --no-interaction, --all output), VI (null in --input
clears, writes never retried), VII (configuration holds default vault identifiers, --verbose shows the request identifier), Technology
(keyring-core and platform stores; five release targets, Homebrew, completions).
Added: none. Removed: none.
-->
# Monica CLI Constitution

## Core Principles

### I. The API Is the Only Way In

The CLI is a client of Monica's public JSON API and nothing else. It MUST NOT read the database,
scrape a web page, call a private endpoint or hold a business rule of its own. Validation, paging,
update semantics, scoping and refusals belong to the API, and a command answers exactly as the
endpoint it calls. A capability the API lacks is added to the API in the `monica` repository first,
then to the CLI.

Rationale: the MCP server learned this the hard way. Two copies of a rule drift, and a client that
holds none cannot disagree with the product.

### II. One Command, One Module

Every command lives in one module under `src/commands/`, named after what it does. A command module
parses nothing (clap does), formats nothing (the output layer does) and talks HTTP only through the
API client. It does three things: build the request, call the client, hand the result to the output
layer. The command tree mirrors the API resources: `monica contacts list`, `monica vaults show`.

Rationale: one named place per command gives each behaviour one test target, and a reader who knows
the API already knows where a command lives.

### III. Simplicity Over Abstraction

Code MUST be written so any contributor can read it without tracing indirection. Repeating a few
short, non critical lines is preferred over a helper. A trait, a generic or a macro is introduced
only when it removes real duplication across several commands or names a concept worth naming.
Comments explain why, never what. Public items carry a `///` doc comment of one sentence.

Rationale: a small team and outside contributors maintain this. Clever Rust costs more reading time
than the duplication it removes.

### IV. Tested Before Merged (NON-NEGOTIABLE)

No change ships without a test covering the behaviour it adds or alters, and the full suite MUST
pass before merge. Each layer is tested once, where it owns the rule:

| Layer | Owns | How |
| --- | --- | --- |
| API client | Requests sent, responses and errors decoded | `wiremock` against recorded API bodies |
| Command | Arguments to request, result to output, exit code | `assert_cmd` on the built binary |
| Output | Human and JSON rendering | `insta` snapshots |

The suite never reaches a real Monica instance or the network. Checking the CLI against a real
instance is a separate, opt in run: tests marked `#[ignore]` under `tests/live/`, run by hand
with `MONICA_LIVE_URL` and `MONICA_API_KEY` set, never in CI and never by default. Test data uses
The Office (US). Tests carry no comments; their names, in snake_case, carry the intent.

Rationale: the binary's behaviour is its contract with scripts, and a snapshot is the cheapest
durable statement of what a user sees.

### V. Scriptable and Predictable Output

- Data goes to stdout, diagnostics and prompts to stderr.
- Every command that prints data accepts `--json`, which prints the API body unchanged apart from
  removing a lone `data` wrapper. The JSON shape is the API's, so it is versioned with the API.
  With `--all`, it prints one JSON array of the records, written as the pages arrive.
- Exit codes are fixed and documented: `0` success, `1` unexpected error, `2` invalid command or
  arguments, `3` authentication failure (401), `4` permission denied (403), `5` not found (404),
  `6` validation failure (422), `7` network or server failure (5xx, timeout, redirect), `8` rate
  limit reached (429).
- When stdout is not a terminal, or `--no-interaction` is given, nothing is interactive: no
  prompt, no spinner, no colour, no pager. A command that would need to ask fails with exit code
  `2` and names the flag that answers it.
- `NO_COLOR` and `--no-color` are honoured. Colour never carries information on its own.
- A record printed for a person shows its `links.web` address, never `links.self`.

Rationale: a CLI is used by scripts and assistants as much as by people. Anything that changes
between a terminal and a pipe without being asked breaks somebody's automation.

### VI. Nothing Is Destroyed Without Being Asked

A command that deletes, empties or overwrites MUST name what it is about to destroy and ask before
it does. `--yes` answers the question in advance and is the only way to run it non interactively.
An update sends only what the user gave: an omitted option leaves the field as it is, and clearing
a field takes an explicit option (`--clear-description`) or `null` in a `--input` document, never
an empty string. A write is never retried automatically, because the API offers no idempotency
key.

Every string shown to a person lives in one catalogue, never hardcoded at the point of use. English
is the source language and ships first. The CLI is then translated into every locale Monica
supports, using Monica's glossary so a product noun reads the same in the CLI as in the web app.
Until then, a new string goes into the catalogue like every other, so translating is filling it and
nothing else. Dates and numbers follow the user's locale, and approximate dates are accepted as the
API accepts them.

Rationale: Monica's rule is that nothing changes under anybody's feet. A terminal makes destruction
one keystroke away, so the warning matters more here, not less.

### VII. Security and Privacy First (NON-NEGOTIABLE)

The CLI reaches somebody's whole personal directory: the people they know, their family, their
health, their addresses. Every design choice assumes the machine is shared, the terminal is
recorded, the network is hostile and the API answer is untrusted. When security and any other
principle disagree, security wins.

- **The key.** An API key lives in the operating system keychain and nowhere else: never in a file,
  an argument, an environment dump, a log, an error, a snapshot or a test fixture. It is read from a
  prompt that does not echo, or from `MONICA_API_KEY` for CI. If no keychain is available, the CLI
  refuses to store the key rather than fall back to a file. In memory it is held in a type that
  redacts itself in `Debug` and is zeroed when dropped. Signing out deletes it from the keychain.
- **The network.** HTTPS only, certificates always verified, no option to turn either off. Plain
  HTTP is accepted for `localhost`, `127.0.0.1` and `::1` only. Redirects are never followed, so
  the key cannot be carried to another host. The CLI talks to the configured instance and to no
  other host: no telemetry, no crash report, no update check, no analytics.
- **Personal data at rest.** The CLI stores no personal data: no cache, no history, no offline
  copy. The configuration holds profile names, instance URLs and default vault
  identifiers, nothing else. A file the user
  asks for (an export) is created with owner only permissions, written atomically, and never
  overwrites an existing file without `--force`.
- **Personal data in diagnostics.** No request body, response body, query string value or record
  field is ever written to a diagnostic, including under `--verbose`, which shows method, path,
  status, duration and the request identifier the API returns (`X-Request-Id`) only.
- **Untrusted output.** Every value from the API is data, never markup or a command. Control
  characters and terminal escape sequences in it are neutralised before it reaches a terminal. Data
  is never passed to a shell, and a link is opened only if it is an HTTPS URL of the configured
  instance.
- **The supply chain.** Dependencies come from crates.io only, through a committed `Cargo.lock`,
  checked against RustSec on every pull request and every day. Release binaries are built in CI
  only, from a tag, with checksums and build provenance.

Rationale: a leak of this data is not recoverable. The user cannot rotate their friends' addresses
or their mother's diagnosis the way they rotate a key, so the only acceptable number of copies of
it outside Monica is zero.

### VIII. Safe Rust

- `#![forbid(unsafe_code)]` at the crate root. No exception without an amendment.
- No `unwrap()`, `expect()` or `panic!` outside tests. `clippy::unwrap_used` and
  `clippy::expect_used` are denied.
- Errors are typed with `thiserror` in the library and turned into a message and an exit code at
  the edge of `main`, in one place. A user never sees a panic or a Rust debug representation.
- Every public type is `Debug`. Types that hold a secret implement it by hand and redact it.

Rationale: a panic is a crash with no explanation, and an error that reaches the user as `Err(..)`
tells them nothing they can act on.

### IX. Accessible in the Terminal

Output reads correctly in a screen reader and in a terminal 80 columns wide. Tables degrade to one
labelled value per line when they do not fit. No information is carried by colour, emoji or box
drawing alone. Animations stop when the output is not a terminal. Every command has a `--help` with
one example.

Rationale: Monica makes WCAG 2.2 AA a delivery condition. The terminal has no WCAG, but the same
people use it.

### X. The Written Record Is Short

Every artifact under `specs/` MUST be as short as it can be and still decide what it decides. A fact
appears in exactly one of them; the others link to it.

| Artifact | Cap |
| --- | --- |
| `spec.md` | 120 lines |
| `plan.md` | 100 lines |
| `research.md` | 80 lines |
| `tasks.md` | one line per task, plus phase headings and the dependency list |
| `data-model.md`, `quickstart.md`, `contracts/*` | 60 lines each, omitted when another artifact carries the content |

A cap MAY be exceeded, and the pull request MUST say which one and why.

Rationale: a specification nobody finishes reading governs nothing.

## Product Invariants

- Monica is mono-user. One API key is one account. The CLI has no notion of roles, members or
  sharing between users.
- An account may hold several profiles (`--profile`), each an instance URL and a key. Self hosted
  and hosted instances are treated identically; the CLI MUST NOT carry a feature for one only.
- Records are addressed by the identifiers the API gives. A vault, a contact or a record outside the
  account is not found, never forbidden, because the API answers that way.
- No artificial intelligence is built into the CLI. It is a tool assistants call, not one that
  calls them.

## Technology and Architecture Constraints

- The CLI is licensed AGPL-3.0-or-later, like Monica. Every file carries the two SPDX lines, or is
  declared in `REUSE.toml` when it cannot hold a comment.
- Rust stable, edition 2024. The toolchain is pinned in `rust-toolchain.toml` and the minimum
  supported version is declared as `rust-version` in `Cargo.toml`. `Cargo.lock` is committed.
- One package producing one binary, `monica`, with a library target so tests reach the code.
  A workspace is an amendment.
- Crates: `clap` (derive) for arguments, `reqwest` with `rustls` for HTTP, `serde` for JSON,
  `thiserror` for errors, `keyring-core` with the platform store crates for the key, `tokio`
  only if `reqwest` needs it. A new direct
  dependency is justified in the pull request that adds it.
- The layout is fixed. New code goes into an existing folder; a new one is an amendment.
  - `src/main.rs`: parse, dispatch, map the error to an exit code. Nothing else.
  - `src/lib.rs`, `src/cli/` (clap definitions), `src/commands/` (one module per command),
    `src/api/` (the client and the API types), `src/output/` (human and JSON rendering),
    `src/config/` (profiles and the keychain), `src/error.rs`.
  - `tests/`: integration tests on the binary, with recorded API bodies in `tests/fixtures/`.
  - `specs/`: Spec Kit features. It holds no code.
- The CLI MUST build and pass its suite on macOS, Linux and Windows.
- Releases are built by CI from a version tag for macOS arm64 and x86_64, Linux arm64 and x86_64
  and Windows x86_64, with checksums, a Homebrew formula and Bash, Zsh and Fish completions. The
  version follows semantic versioning, and a change to a flag, an exit code or the JSON shape is
  a breaking change.

## Development Workflow and Quality Gates

- Every task starts on a branch cut from an up to date `main`, named `YYYY-MM-DD-{name}`.
- Commits and pull request titles follow Conventional Commits with a scope, and the subject reads
  as one short sentence naming the outcome: `feat(contacts): list contacts of a vault`.
- Names follow ASD-STE100: one word for one meaning, literal and precise. The CLI uses the same
  nouns as Monica's glossary (vault, contact, template, reminder).
- Prose in documentation and README files does not use dashes as punctuation.
- Claude Code is never mentioned in pull request descriptions or comments.
- Before a change is done: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` (or `cargo nextest run`), `cargo deny check` and `reuse lint` all pass, and
  `--help` of every touched command has been read.
- CI is the gate and runs all of the above on the three platforms. A red pipeline blocks merge.
- A change touching the key, the HTTP client, the configuration, a file the CLI writes, the
  rendering of API data or a dependency is security sensitive. Its pull request has a Security
  section naming the threats considered and how each is handled, and `/security-review` has run on
  it with every finding fixed or answered.
- A vulnerability is reported privately, as `SECURITY.md` says, never in a public issue.
- When an implementation is unclear, ask before writing code rather than guess.

## Governance

This constitution supersedes other conventions in this repository. Within it, principle VII
(security and privacy) prevails over every other principle. Where it conflicts with what
the code does, that is a defect in one of the two, and the pull request that finds it says which
and fixes it.

Monica's API and its constitution govern what the product does. This file governs how the CLI is
built. Where the CLI would need the API to behave differently, the change is made in Monica.

Amendments are a pull request changing this file, stating what changed and why. Operational
guidance (style details, test helpers) belongs in `CLAUDE.md` and `.claude/rules/`, which MUST stay
consistent with this file and point at it rather than restate it.

Versioning: MAJOR for removing or redefining a principle, MINOR for a new principle or materially
expanded guidance, PATCH for wording that changes no obligation.

Compliance is reviewed at pull request time. A reviewer MUST be able to name the command module,
its tests, and the API endpoint it calls.

**Version**: 2.0.0 | **Ratified**: 2026-12-10 | **Last Amended**: 2026-12-10
