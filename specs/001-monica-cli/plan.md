# Implementation Plan: Monica CLI (MVP)

**Branch**: `001-monica-cli` | **Date**: 2026-12-10 | **Spec**: [spec.md](spec.md)

## Summary

Build the `monica` binary in this repository (crate skeleton already there) as a thin client of `/api/v1`, one module per command, mapped to endpoints in [contracts/commands.md](contracts/commands.md). Two server changes come first, in `../monica`: attribution of API key changes (G1) and untrimmed note bodies (G2), see [research.md](research.md).

## Technical Context

**Language/Version**: Rust stable, edition 2024, toolchain pinned by `rust-toolchain.toml`; PHP 8.4 and Laravel for G1 and G2.
**Primary Dependencies**: listed once in research.md, "Crates".
**Storage**: one TOML configuration file and one keychain entry per instance ([data-model.md](data-model.md)); no cache.
**Testing**: `cargo nextest` with `assert_cmd`, `wiremock`, `insta`; PHPUnit for G1 and G2.
**Target Platform**: macOS arm64 and x86_64, Linux arm64 and x86_64, Windows x86_64.
**Project Type**: command line tool, plus a small API change.
**Performance Goals**: `monica --version` under 10 ms; release binary under 8 MB on macOS arm64 (CLI rules).
**Constraints**: no personal data at rest; `--all` memory flat; 60 requests a minute per user on the API.
**Scale/Scope**: 38 commands across 9 groups.

## Constitution Check

Two constitutions apply: Monica's for G1 and G2, the CLI's (`.specify/memory/constitution.md`, 2.0.0) for the binary. Version 2.0.0 is the amendment that aligned it with the brief.

| Gate | Result |
| --- | --- |
| Monica I, Actions hold the logic | Pass. G1 is middleware setting a request attribute `LogUserAction` already reads; G2 is a middleware exception |
| Monica III, Tested before merged | Pass. G1: a controller test proving a change through a key is logged with source `api` and the key id. G2: a note test with surrounding whitespace |
| Monica X, Everything through the API | Pass. G1 makes the existing log promise true |
| Monica XI and CLI X, short record | Pass. Every artifact under its cap |
| CLI I, the API is the only way in | Pass. Missing capabilities are G1 to G4, fixed in Monica or documented |
| CLI II, one command one module | Pass. Layout below |
| CLI IV, tested | Pass. Client against `wiremock` with bodies copied from Monica's feature tests, commands through `assert_cmd`, output through `insta`; opt in live tests in `tests/live/` |
| CLI V, exit codes | Pass. Nine codes, as amended in 2.0.0 |
| CLI V, `--json` is the API body | Pass |
| CLI VI, confirmation and clearing | Pass. `--yes`; clearing through explicit flags or `null` in `--input` |
| CLI VII, security | Pass. Keychain only, no key flag, HTTPS, no redirects, no data at rest; the configuration holds vault identifiers, as amended in 2.0.0 |
| CLI VIII, safe Rust | Pass |
| CLI IX, accessible output | Pass. Tables fall back to one value per line under 80 columns |

## Project Structure

```text
specs/001-monica-cli/   plan.md research.md data-model.md quickstart.md contracts/commands.md tasks.md

../monica (G1 and G2)
app/Http/Middleware/EnsureApiTokenIsAccepted.php   sets log_source and log_source_detail
app/Http/Resources/LogResource.php                 returns source and source detail
bootstrap/app.php                                  TrimStrings exception for the note body
tests/Feature/Controllers/Api/                     the two tests

this repository
src/main.rs            parse, dispatch, error to exit code
src/cli/               clap definitions, one file per group, input.rs (`--input`), confirm.rs (`--yes`)
src/commands/          auth/ profiles/ vaults/ contacts/ relationships/ knowledge/ life_events/ reminders/ keep_in_touch/ completions.rs
src/api/               client.rs (HTTP, retries, paging), one file per resource with its narrow types
src/output/            human.rs, json.rs, table.rs, messages.rs (catalogue), sanitize.rs
src/config/            profile.rs, keychain.rs (trait, platform and mock stores)
src/error.rs
tests/                 one file per group, fixtures/ copied from Monica, live/ opt in against a real instance
.github/workflows/release.yml, dist-workspace.toml   cargo-dist
README.md CONTRIBUTING.md SKILL.md
```

**Structure Decision**: the CLI layout is the one its constitution fixes; nothing new at the top level.

## Complexity Tracking

None. The three conflicts between the brief and the CLI rules (exit codes, vault in the configuration, retries) were resolved by amending the constitution to 2.0.0 and `.claude/CLAUDE.md`.
