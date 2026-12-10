# Monica CLI

The command line client of Monica, written in Rust. It talks to Monica's public JSON API and to
nothing else. The constitution, `.specify/memory/constitution.md`, governs this repository: its
principles, the layout of the tree, the stack and the quality gates. Read it before your first
change. This file holds the operational rules and does not restate it.

## General

- Talk to me as an equal: neutral, objective and critical. Say so when you disagree, and skip the praise.
- Write plain prose, with no ornamental phrasing and no emojis.
- Pass quiet flags to noisy commands (`cargo build -q`, `cargo nextest run --status-level fail`).

## When to keep going and when to stop

- When a step does not need my input, keep going. Put status notes in the same message as your next action.
- Stop and ask only when you cannot continue without me, or before anything destructive: deleting
  data, force pushing, publishing, or changing anything outside this repository. A choice the
  constitution, this file and the code do not settle, and that changes what you build, counts.
- Never tag a release, publish a crate or push a release artifact. Releases are mine.
- When a subagent reports back, check its evidence before you accept it.
- End every run with three headings: **Blocked on me**, **Changed**, **Found**. Mark anything you
  could not confirm, and say where you looked.

## Which rules win

1. What I ask in the conversation. If it contradicts the constitution, say so and propose an amendment.
2. The constitution.
3. The code already there, checked in the files next to the one you edit.
4. This file.
5. The Rust API Guidelines, Clippy and rustfmt defaults, for anything none of the above answers.

## The API is in `../monica`

The CLI holds no business rule. Before you write a command, read the endpoint it calls:

- `../monica/routes/api.php` for the route, `../monica/app/Http/Controllers/Api/` for validation,
  paging and the response, `../monica/resources/docs/api/` for the public reference.
- An update keeps every field it is not given and clears a field sent as `null`. Model that exactly:
  an omitted option is not serialized, a clear option serializes `null`, an empty string is never
  sent to mean "clear".
- A list is paged and answers `{data, meta}`. Expose `--page`, `--limit` (sent as `per_page`) and
  `--all`, with the API's defaults, never a paging scheme of your own. A list the API answers
  without `meta` takes none of the three.
- A record of another account answers not found. Map it to exit code 5, never to "forbidden".
- If the CLI needs something the API does not offer, stop and tell me. The fix goes in `monica`.
- Test fixtures are real response bodies of the controller, copied from its feature test or the
  public reference, never invented by hand.

## Rust

### Toolchain and crate settings

- Stable only. No nightly feature, no `rustfmt` option that needs nightly.
- `Cargo.toml` declares `edition = "2024"`, `rust-version`, `license = "AGPL-3.0-or-later"`.
- Lints live in `Cargo.toml`, never in `#![...]` attributes scattered in files:

  ```toml
  [lints.rust]
  unsafe_code = "forbid"
  missing_docs = "warn"
  unreachable_pub = "warn"

  [lints.clippy]
  pedantic = { level = "warn", priority = -1 }
  allow_attributes = "deny"
  allow_attributes_without_reason = "deny"
  dbg_macro = "deny"
  exit = "deny"
  expect_used = "deny"
  indexing_slicing = "deny"
  panic = "deny"
  print_stderr = "deny"
  print_stdout = "deny"
  todo = "deny"
  unimplemented = "deny"
  unwrap_used = "deny"
  ```

  CI runs Clippy with `-D warnings`, so a warning is a failure.
- To silence a lint, write `#[expect(clippy::lint_name, reason = "...")]` on the narrowest item.
  `#[allow]` is denied. `expect` fails when the lint stops firing, so a stale exemption cannot rot.
  The output module is the one place allowed to expect `print_stdout` and `print_stderr`.
- Tests may unwrap. Put `#[expect(clippy::unwrap_used, reason = "test")]` on the test module, not
  on each function.
- Release profile, measured with `hyperfine` and `cargo bloat` before any change to it:

  ```toml
  [profile.release]
  codegen-units = 1
  lto = "fat"
  panic = "abort"
  strip = true
  ```

### Code

- `main.rs` parses, dispatches, and turns the error into a message and a `std::process::ExitCode`.
  `main` returns `ExitCode`. Nothing calls `std::process::exit`.
- One error enum per module with `thiserror`, each variant saying what failed and on what. Errors
  are converted with `#[from]` or an explicit `map_err` that adds context. No `Box<dyn Error>`, no
  `anyhow`, no `String` as an error type.
- The message a user reads is written once, in the error's `Display`, and names what to do next
  (`run monica auth login`). Never show `{:?}` of an error to a user.
- Identifiers are newtypes (`VaultId`, `ContactId`) with `#[serde(transparent)]`, so a vault id
  cannot be passed where a contact id is expected.
- Response types tolerate fields they do not know. Never put `deny_unknown_fields` on a type the
  API sends: the API adds fields without a version change. Request types do the opposite and send
  only what the user gave, with `#[serde(skip_serializing_if = "Option::is_none")]`.
- A nullable field the API may omit is `Option<T>`. A field an update may set, clear or leave alone
  is a three state type (`Patch<T>`: `Unchanged`, `Clear`, `Set(T)`), never `Option<Option<T>>`
  spelled out at each call site.
- Borrow by default. Take `&str`, `&[T]`, `&Path`. Take ownership only to store. A `.clone()` added
  to satisfy the borrow checker needs a reason, or a different design.
- No `unwrap`, `expect`, indexing with `[]`, or `as` casts that truncate. Use `get`, `?`,
  `try_from`. A `match` on an enum this crate owns lists every variant; no `_ =>` arm.
- Prefer iterators to index loops, `let else` to nested `if let`, early return to `else`.
- No global mutable state, no `lazy_static`. `std::sync::LazyLock` only for a value that is truly
  constant.
- Keep functions short enough to read without scrolling. Split by meaning, not by line count, and
  follow the constitution: repeating three trivial lines beats a helper nobody can name.
- Visibility is the smallest that compiles: private, then `pub(crate)`, then `pub`.
- No trait with one implementation, except the keychain, which tests replace with an in memory one.

### Runtime behaviour

- Nothing runs before argument parsing. `--help`, `--version` and shell completion never touch the
  network, the keychain or the configuration file.
- One HTTP client per process, built on first use, with rustls, a connect timeout, a total timeout
  and `User-Agent: monica-cli/<version>`. Every request carries `Accept: application/json`.
- Retry only `GET`, only on 429, 502, 503 and 504, at most three times, honouring `Retry-After`.
  Never retry a write (`POST`, `PUT`, `DELETE`): the API has no idempotency key.
- The async runtime is `tokio` with `flavor = "current_thread"`. Enable only the features used.
- Write output through one locked, buffered stdout. A broken pipe (`monica contacts list | head`)
  ends the process quietly with exit code 0, never with an error or a panic.
- Ctrl+C exits with code 130 and prints nothing but a newline.
- Detect a terminal with `std::io::IsTerminal` on the stream you are about to write to, not on stdin.
- Configuration lives in the platform's configuration directory (`XDG_CONFIG_HOME` on Linux) and
  honours `MONICA_CONFIG_DIR` for tests. It is TOML, written atomically (temporary file, then rename),
  with mode 0600 on Unix.

### Performance

- Budget: `monica --version` starts in under 10 ms and the release binary stays under 8 MB on
  macOS arm64. A change that breaks either says so with the `hyperfine` or `cargo bloat` numbers.
- Stream large lists to stdout as pages arrive; never collect every page before printing.
- Deserialize into borrowed or narrow types when only a few fields are shown. Do not build a
  `serde_json::Value` to read three keys.
- No allocation in a loop that a capacity hint or a reused buffer avoids, but no micro
  optimization without a measurement that shows it matters.

### Dependencies

- Read a crate's documentation on docs.rs or through Context7 before using its API. Do not write
  from memory.
- Every new direct dependency is justified in the pull request: what it does, why the standard
  library or an existing dependency cannot, its licence, its maintenance.
- `default-features = false`, then enable exactly the features used.
- `cargo deny check` enforces licences compatible with AGPL-3.0-or-later, bans duplicate major
  versions where avoidable, and fails on any RustSec advisory. `cargo machete` finds unused ones.
- Never add `openssl` or `native-tls`. TLS is rustls.

## Security

Principle VII of the constitution is non negotiable and wins over every other rule, including
performance and simplicity. This is how it is applied. When a rule below and convenience disagree,
the rule wins and you tell me what it cost.

### The API key

- Held as `secrecy::SecretString` from the moment it is read. `expose_secret()` is called in exactly
  one place: where the `Authorization` header is built, and that header value is marked sensitive.
  Never `format!`, `Display`, clone into a `String`, or serialize the key.
- Read from a prompt that does not echo, or from `MONICA_API_KEY`. There is no `--api-key` flag and
  there will never be one: arguments end up in shell history and in `ps`.
- Stored with `keyring-core` and the platform store crates, under the origin of the instance (`https://host:port`), not under the
  profile name alone. Changing a profile's URL therefore never sends the old key to the new host.
- No file backed keychain, no fallback. When the platform keychain is unavailable, fail and point at
  `MONICA_API_KEY`.

### The HTTP client

- `redirect::Policy::none()`. A 3xx is an error naming the target, never followed.
- HTTPS enforced in code, with an exception for loopback hosts only. An instance URL with user
  information, a fragment or a scheme other than `https` (or `http` on loopback) is refused when it
  is saved, not when it is used.
- rustls, with the platform's certificate store so a self hosted instance behind a company CA works.
  Never `danger_accept_invalid_certs`, `danger_accept_invalid_hostnames` or a custom verifier.
- Response bodies are capped (32 MiB) and every request has a timeout, so a hostile or broken
  server cannot exhaust memory or hang the process.
- `reqwest::Error` prints the URL, query included. Strip it with `without_url()` before it reaches
  any message.

### Personal data

- Nothing from a response is written anywhere except stdout, or a file the user named. No cache, no
  temporary file left behind, no history.
- `--verbose` prints method, path, status, duration and the `X-Request-Id` the API returns, which
  names the request in Monica's integration activity. Never a body, another header value, or a
  query string value (search terms are personal data).
- The panic hook prints a fixed sentence and the source location, never the payload, which may
  carry data.
- A file the user asks for: `tempfile::NamedTempFile::new_in` the target's directory (owner only by
  default), then `persist_noclobber`. `--force` is the only way to replace an existing file.
- The configuration directory is created 0700 and the file 0600. On Unix, the CLI refuses to read a
  configuration file or directory that a group or other users can write: whoever edits it chooses
  where the key is sent.

### Output of untrusted data

- In human output, every string from the API passes through one sanitizer before it is written:
  C0 and C1 control characters (except newline and tab in multi line fields), `ESC` sequences, and
  bidirectional overrides (U+202A to U+202E, U+2066 to U+2069) are replaced by a visible escape.
  A contact named `\x1b]0;Scranton\x07` must print as text, not retitle the terminal.
- JSON written to a terminal escapes U+0080 to U+009F and the bidirectional controls as `\uXXXX`,
  which is still valid JSON. JSON written to a pipe is left as serde writes it.
- `std::process::Command` is never called with data from the API. Opening `links.web` goes through
  one function that checks the URL is HTTPS on the configured instance's origin.
- Shell completion is static. It never calls the API.

### Supply chain

- `deny.toml`: crates.io only (`unknown-registry` and `unknown-git` denied), yanked crates denied,
  every RustSec advisory denied, licences limited to an allow list compatible with AGPL-3.0-or-later.
- Before adding a crate, read its `build.rs` and any procedural macro it ships, check its download
  count, maintainers and last release, and report how many transitive crates it adds (`cargo tree`).
  Prefer a crate with no build script.
- Release binaries are built with `cargo auditable`, so the dependency list ships inside the binary.
- GitHub Actions are pinned by full commit SHA, workflows default to `permissions: contents: read`,
  `actions/checkout` runs with `persist-credentials: false`, and `pull_request_target` is never used.
  Releases carry checksums and a build provenance attestation. A scheduled workflow runs
  `cargo deny check advisories` daily.

### Proving it

Each rule above has a test, and these exist before the first command ships:

- A canary key (`sk-canary-dunder-mifflin`) is configured for the whole integration suite, and a test
  runs every command, success and failure, asserting the canary appears in no stdout, stderr or
  snapshot.
- A redirect, a plain HTTP URL, a URL with user information and an oversized body are each refused.
- A contact name carrying escape sequences and bidirectional overrides renders neutralised.
- A configuration file writable by others is refused. A file the CLI writes is 0600.
- After a profile's URL changes, the request to the new host carries no `Authorization` header.

## Testing

The layers and what each owns are in the constitution, principle IV. How to write them:

- Integration tests in `tests/` drive the built binary with `assert_cmd` and `predicates`, against
  a `wiremock` server whose URL is passed by environment. Each test gets its own `tempfile`
  configuration directory and an in memory keychain. No test reads `HOME` or the real keychain.
- Rendering is proven with `insta` snapshots. Review them with `cargo insta review`; never accept a
  snapshot you have not read. Redact anything that varies (version, dates relative to now).
- Unit tests sit in a `#[cfg(test)] mod tests` at the bottom of the file they test.
- Name tests in snake_case after the behaviour: `it_exits_with_code_3_when_the_vault_does_not_exist`.
- One behaviour per test. Arrange, act, assert, separated by a blank line, no comments.
- Data comes from The Office (US): Michael Scott, Dwight Schrute, Dunder Mifflin Scranton.
- No `sleep`, no real network, no dependency on test order. The suite runs under `cargo nextest`
  in parallel and must pass three times in a row.
- Every exit code, `--json` on every command that prints data, the non interactive refusal of a
  destructive command without `--yes`, and the broken pipe case each have a test.

## Writing

- Every `.rs` file starts with the licence notice, nothing above it:

  ```rust
  // SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
  // SPDX-License-Identifier: AGPL-3.0-or-later
  ```

- Comments: none by default. A comment explains why, never what. Every `pub` item has a `///`
  sentence ending with a period. A doc example compiles and runs under `cargo test --doc`.
- Help text is written for a person in a hurry: the `about` line is one sentence without a final
  period, and every command's `long_about` ends with one runnable example.
- User facing strings go through the catalogue (constitution, principle VI). No literal message in
  a command module.
- Never use dashes (— or -) as punctuation in prose, documentation or README files. Rephrase with a
  period, a comma or parentheses.
- Use Monica's nouns exactly: vault, contact, template, reminder, life event, relationship. Never a
  synonym.

## Naming

Every name (file, module, function, type, variable, flag, commit, branch) uses precise,
professional vocabulary, following ASD-STE100: one word for one meaning, common concrete terms, no
slang, no metaphor, no unexplained abbreviation, verbs that name the actual operation. A module
that deletes contacts is `delete_contact`, not `remove_contact` or `nuke`.

Rust conventions on top: the Rust API Guidelines naming rules (C-CASE, C-CONV): `as_` is free,
`to_` is expensive, `into_` consumes, no `get_` prefix on a getter. Command flags are kebab case
and match the API's field names (`--first-name` for `first_name`).

## Git and GitHub

- One branch per task, cut from an up to date `main`, named `YYYY-MM-DD-{name}`. A session that
  starts on a `claude/...` branch is fine; it is renamed when the pull request is created.
- Conventional Commits with a scope: `type(scope): sentence`. The sentence names the outcome, short:
  `feat(contacts): list contacts of a vault`, not `feat(contacts): add a command that lists the
  contacts that belong to a vault`.
- Scopes, lowercase, exactly as listed. Do not invent one; ask.

  | Scope | Area |
  | --- | --- |
  | `auth` | Signing in, profiles, the keychain |
  | `vaults`, `contacts`, `relationships`, `knowledge`, `life-events`, `reminders`, `keep-in-touch`, `templates`, `locations`, `possessions` | Commands for that resource |
  | `api` | The HTTP client and the API types |
  | `output` | Human and JSON rendering, tables, colour, exit codes |
  | `config` | The configuration file and directories |
  | `i18n` | The string catalogue and translations |
  | `docs` | README, constitution, specifications, these rules |
  | `tests` | The suite, when no command changes |
  | `deps`, `build`, `ci` | Dependencies, Cargo and build settings, CI |

- Never mention Claude Code in pull request descriptions, pull request comments or issue comments.

## Spec Kit

Features go through `/speckit-specify`, `/speckit-plan`, `/speckit-tasks`, `/speckit-implement`.
The length caps on every artifact are in the constitution, principle X, and are not optional.

## When a change is done

All of these pass before a commit, in this order, with nothing skipped. They are the jobs of
`.github/workflows/ci.yml`, run locally:

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo nextest run --all-features --locked
cargo test --doc --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features --locked
cargo llvm-cov nextest --all-features --locked --fail-under-lines 90
git diff main... > target/change.diff && cargo mutants --in-diff target/change.diff --test-tool nextest
cargo deny --locked check
cargo machete
uvx --from 'reuse[charset-normalizer]' reuse lint
```

A change to `.github/` also passes `uvx zizmor --offline --persona pedantic .github` and
`uvx --from actionlint-py actionlint`.

What CI adds that you cannot skip by being careful locally:

| Gate | Rule |
| --- | --- |
| Three platforms | Clippy and the suite pass on Linux, macOS and Windows |
| Stability | The suite passes three times in a row |
| Minimum Rust version | The suite passes on the `rust-version` of `Cargo.toml` |
| Coverage | 90% of lines. A drop is fixed with tests, never by lowering the threshold |
| Mutation testing | Every mutant of a changed line is caught. A surviving mutant is a missing test |
| Binary size | The release binary stays under 8 MiB on macOS arm64 |
| Pull request title | `type(scope): sentence`, scope from the list above |
| CodeQL | Rust and workflow analysis, no new alert |

The `default` ruleset of `main` asks for four statuses: `Required checks`, which fails when any
job of `ci.yml` fails or is cancelled, `Validate PR title`, `Analyze (actions)` and
`Analyze (rust)`. It also refuses a change that brings a new CodeQL alert of any severity. A job
added to `ci.yml` goes in the `needs` of `Required checks` in the same change; a new workflow that
runs on pull requests gets its check added to the ruleset.

A change that is security sensitive (constitution, Development Workflow) also gets `/security-review`,
with every finding fixed or answered in the pull request's Security section.

Then, for every command the change touches: read its `--help`, run it once against the mock with
and without `--json`, and once piped into `head`. Say in **Changed** which of these you ran and
what they printed. If one fails, the change is not done.
