<!--
SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
SPDX-License-Identifier: AGPL-3.0-or-later
-->

# Contributing to Monica CLI

Thank you for helping. This file says how the project is organised and what a change needs before
it is merged. The rules that govern the code are in the constitution,
[.specify/memory/constitution.md](.specify/memory/constitution.md); read it before your first change.

## What belongs here

The CLI holds no business rule. It sends what the user gives to Monica's public JSON API and shows
what Monica answers. If a command needs something the API does not offer, the change goes in
[monicahq/monica](https://github.com/monicahq/monica) first, never as a workaround here.

Before writing a command, read the endpoint it calls in the Monica repository: `routes/api.php`
for the route, `app/Http/Controllers/Api/` for validation, paging and the response, and
`resources/docs/api/` for the public reference.

## Set up

- Rust stable, at the version of `rust-toolchain.toml`. The minimum supported version is the
  `rust-version` of `Cargo.toml`.
- `cargo nextest`, `cargo llvm-cov`, `cargo mutants`, `cargo deny` and `cargo machete` for the
  checks below, and `uv` for `reuse`, `zizmor` and `actionlint`.

```sh
cargo build
cargo nextest run
```

## Layout

| Path | Holds |
| --- | --- |
| `src/api/` | The HTTP client, the API types and one module per resource |
| `src/cli/` | The command line arguments, parsed with `clap` |
| `src/commands/` | One module per command, named after what it does |
| `src/output/` | Tables, records, JSON, the sanitizer and the message catalogue |
| `src/config/` | Profiles, the configuration file and the keychain |
| `tests/` | One suite per command group, driving the built binary |
| `tests/fixtures/` | Real answers of Monica, copied from its feature tests or its API reference |
| `tests/live/` | Opt in checks against a real instance |
| `specs/` | The specification, plan and tasks of each feature |

## Tests

- Each suite drives the built binary with `assert_cmd` against a `wiremock` server, with its own
  temporary configuration directory. No test reaches the network, reads `HOME` or touches the
  system keychain.
- Fixtures are real response bodies of Monica. Never write one by hand.
- Test data comes from The Office (US): Michael Scott, Pam Beesly, Dunder Mifflin Scranton.
- Every test signs in with the key `sk-canary-dunder-mifflin`, and `tests/secrets.rs` checks that
  no command prints or stores it.
- Name a test after the behaviour it proves: `it_exits_with_code_5_when_the_note_does_not_exist`.

### Against a real Monica

The tests of `tests/live/` are ignored by default and never run in CI. Run them by hand, against a
vault kept for tests: the CLI deletes neither contacts nor notes, so each run leaves a contact and
a note behind.

```sh
MONICA_LIVE_URL=https://monica.example MONICA_API_KEY=... MONICA_LIVE_VAULT=<id> \
    cargo test --test live -- --ignored --test-threads 1
```

## Before you open a pull request

Run the checks CI runs, in this order:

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

CI adds what a careful local run cannot: Clippy and the suite on Linux, macOS and Windows, three
runs in a row, the minimum Rust version, 90% line coverage, every mutant of a changed line caught,
a release binary under 8 MiB on macOS arm64, and CodeQL. The macOS jobs run on a runner of the
maintainers and fail for a pull request opened from a fork.

Then run each command you changed once against a mock server, with and without `--json`, and once
piped into `head`.

## Commits and pull requests

- Branch from an up to date `main`, named `YYYY-MM-DD-name`.
- Conventional Commits with a scope from this list: `type(scope): sentence`, the sentence naming
  the outcome.

  | Scope | Area |
  | --- | --- |
  | `auth` | Signing in, profiles, the keychain |
  | `vaults`, `contacts`, `relationships`, `knowledge`, `life-events`, `reminders`, `keep-in-touch`, `templates`, `locations`, `possessions` | Commands for that resource |
  | `api` | The HTTP client and the API types |
  | `output` | Human and JSON rendering, tables, colour, exit codes |
  | `config` | The configuration file and directories |
  | `i18n` | The string catalogue and translations |
  | `docs` | README, constitution, specifications |
  | `tests` | The suite, when no command changes |
  | `deps`, `build`, `ci` | Dependencies, Cargo and build settings, CI |

- The pull request title follows the same format. A new dependency is justified in the
  description: what it does, why the standard library or a current dependency cannot, its licence
  and its maintenance.

## Security

The API key is held in memory as a secret, stored only in the system keychain, and never printed.
Personal data from Monica is never written anywhere but stdout or a file the user named. Read the
Security section of the constitution before touching the HTTP client, the keychain or the output.
Report a vulnerability privately, as [SECURITY.md](SECURITY.md) says.
