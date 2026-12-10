# Feature Specification: Monica CLI (MVP)

**Feature Branch**: `001-monica-cli` · **Created**: 2026-12-10 · **Status**: Draft · **Input**: Monica CLI MVP specification (official command line client, repository `monicahq/cli`).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Sign in to an instance and pick a vault (Priority: P1)

A person connects the CLI to Monica Cloud or their own instance with an API key they already hold, keeps several profiles apart, and chooses the vault later commands work in.

**Why this priority**: no other command works without a profile, a credential and a vault. **Independent Test**: sign in interactively and through environment variables alone, list vaults, select one, and see the status of the active profile without the key ever being shown.

**Acceptance Scenarios**:
1. **Given** no profile, **When** the person signs in to the cloud with a valid key, **Then** the key is checked against the instance and stored in the system credential store, and the status shows the instance and account, never the key.
2. **Given** an invalid key, **When** sign in validates it, **Then** nothing is stored and the command exits with code 3.
3. **Given** two profiles, **When** the person switches profile or passes `--profile`, **Then** each command reaches only that profile's instance with that profile's key and vault.
4. **Given** a command that needs a vault and none selected or passed, **When** it runs, **Then** it fails with exit code 2 and says how to choose one.

### User Story 2 - Find and maintain contacts and relationships (Priority: P1)

A person or script lists, searches, reads, creates and updates contacts within the vault's templates, and links contacts through the account's relationship types.

**Why this priority**: contacts are the heart of Monica. **Independent Test**: search a contact, create one from flags and one from a JSON document carrying custom fields, update a field, link two contacts, then delete the link with `--yes`.

**Acceptance Scenarios**:
1. **Given** a search matching several contacts, **When** it runs with `--json`, **Then** every match is returned with its identifier so the caller can disambiguate.
2. **Given** a create that misses a field the template requires, **When** it is sent, **Then** the server's validation message is shown and the exit code is 6.
3. **Given** an update document with a field set to null and another omitted, **When** it is sent, **Then** the first is cleared and the second is kept.
4. **Given** a relationship delete without `--yes` in non-interactive mode, **When** it runs, **Then** nothing is deleted and the exit code is 2.

### User Story 3 - Work with knowledge notes as Markdown (Priority: P2)

A person lists folders, searches notes, prints a note, and creates or updates notes from a file or standard input. **Independent Test**: create a note from a Markdown file, read it back, and find it byte for byte identical.

**Acceptance Scenarios**:
1. **Given** a Markdown file with front matter, tables and trailing whitespace, **When** it is sent as a note and read back, **Then** the content is unchanged.

### User Story 4 - Record life events, reminders and keep in touch (Priority: P2)

A person records a life event with participants and type fields, creates and updates reminders, lists upcoming reminders, sees who the instance says to reconnect with, and snoozes a contact. **Independent Test**: create a life event from flags and from JSON, create a reminder, list keep in touch, snooze a contact, and see the server's new date.

**Acceptance Scenarios**:
1. **Given** a life event type with its own fields, **When** the event is created from a JSON document, **Then** the fields reach the server as given and its validation decides the result.
2. **Given** keep in touch lanes, **When** they are listed, **Then** the CLI shows the server's order and dates without computing any of its own.

### User Story 5 - Drive Monica from an AI agent or script (Priority: P2)

An agent installs the binary, authenticates through environment variables, reads `SKILL.md`, and performs every MVP operation without a prompt, reading JSON and exit codes. **Independent Test**: with `--no-interaction --json` and no terminal attached, run every MVP command and parse each output and exit code.

**Acceptance Scenarios**:
1. **Given** no terminal, **When** a command would prompt, **Then** it fails at once with exit code 2 and names the missing flag.
2. **Given** an empty collection, **When** it is listed with `--json`, **Then** stdout is a valid document whose collection is an empty array and nothing else is written to stdout.

### Edge Cases

- A URL over plain HTTP is refused unless its host is `localhost`, `127.0.0.1` or `::1`.
- A redirect is never followed, so the key never reaches another host; the command fails with exit code 7 and names the target.
- The system credential store is unavailable: sign in refuses to store the key and points to environment variables; nothing falls back to a plain file.
- The server answers 429: reads wait as the server asks and retry; writes are not retried and exit with code 8.
- `--all` on a large collection streams page by page and never holds the whole collection in memory.
- A record in another account or vault answers not found (code 5), exactly as the API does.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The CLI MUST reach Monica only through its public JSON API, holding no business rule, validation, template or scheduling logic of its own.
- **FR-002**: The CLI MUST provide `auth login|logout|status`, `profiles list|switch`, `vaults list|show|use`, and the contacts, relationships, knowledge, life events, reminders and keep in touch commands of the input, adapted to the routes the API offers.
- **FR-003**: Sign in MUST offer Monica Cloud (`https://my.monicahq.com`) or a self hosted URL, take the key through a masked prompt, validate it, and store it only in the operating system's credential store.
- **FR-004**: `MONICA_URL`, `MONICA_API_KEY`, `MONICA_PROFILE` and `MONICA_VAULT` MUST override the active profile, and the key MUST never be accepted as a command argument.
- **FR-005**: A profile MUST hold a name, an instance URL, a reference to its stored credential and a default vault; selecting a vault MUST NOT change anything on the server.
- **FR-006**: Logout MUST remove only the local credential and MUST NOT revoke the key on the server.
- **FR-007**: The global options `--json`, `--profile`, `--vault`, `--no-interaction`, `--quiet`, `--verbose`, `--help` and `--version` MUST behave the same on every command they apply to.
- **FR-008**: Default output MUST be tables for collections and readable records otherwise, honour `NO_COLOR` and `--no-color`, and show progress only on an interactive terminal.
- **FR-009**: `--json` output MUST be one valid document on stdout (the API body, or with `--all` an array of its records), with every diagnostic on stderr.
- **FR-009a**: Control characters and terminal escape sequences in API values MUST be neutralised before they reach a terminal.
- **FR-010**: Create and update commands MUST accept `--input <file>` and `--input -`, and MUST preserve the difference between an omitted field and an explicit null.
- **FR-011**: Note content MUST travel from file or stdin to the server and back byte for byte.
- **FR-012**: Collection commands MUST accept `--page`, `--limit` (capped by the server's maximum) and `--all`.
- **FR-013**: Exit codes MUST follow the table of the input: 0 success, 1 unexpected, 2 usage, 3 authentication, 4 permission, 5 not found, 6 validation, 7 network or server, 8 rate limit.
- **FR-014**: Destructive commands MUST ask for confirmation interactively, and without a terminal MUST refuse unless `--yes` is given.
- **FR-015**: No output, error, log or file MUST contain a credential, a raw request or response body, or any persisted copy of contact, note or life event content.
- **FR-016**: The CLI MUST require HTTPS with certificate validation, send no telemetry, and keep no local cache or activity journal.
- **FR-017**: Every request MUST be attributable in Monica's account log to the API key that made it, through the server's existing integration activity.
- **FR-018**: The repository MUST ship `README.md`, `CONTRIBUTING.md` and `SKILL.md`, the last covering every topic listed in section 19 of the input.
- **FR-019**: Releases MUST publish standalone binaries for macOS arm64 and x86_64, Linux arm64 and x86_64 and Windows x86_64, with checksums, a Homebrew formula and Bash, Zsh and Fish completions.
- **FR-020**: A missing API capability MUST be recorded as a gap in this feature's research, never worked around in the CLI.

### Key Entities

- **Profile**: a named pairing of an instance URL, a credential reference and a default vault, stored locally without secrets.
- **Credential**: an existing Monica API key, held only in the system credential store or in the environment.
- **Command result**: the JSON document or human view of one command, plus its exit code.

## Success Criteria *(mandatory)*

- **SC-001**: A new user installs the binary and lists their contacts in under 3 minutes, with no language runtime installed.
- **SC-002**: 100% of MVP commands run to completion with `--no-interaction` and no terminal attached.
- **SC-003**: A scan of stdout, stderr and local files across the whole test suite finds the test key 0 times.
- **SC-004**: Every `--json` output in the test suite parses and validates against its documented shape.
- **SC-005**: A note of any content round trips identically in 100% of tested cases, including non ASCII and trailing whitespace.
- **SC-006**: `--all` over 10,000 records keeps memory flat whatever the collection size.
- **SC-007**: Every change made through the CLI appears in the account log attributed to the key that made it.

## Assumptions

- The CLI lives in `monicahq/cli` under AGPL-3.0-or-later. A gap it finds in the API is fixed in `monicahq/monica` first.
- Keys are the account's existing API keys; the CLI is a "Personal script" client. A dedicated CLI client kind would be a server change, documented separately if wanted.
- Contacts are listed per vault and edited through the API's name and section routes; searching uses the vault search.
- Keep in touch maps to the vault's keep in touch lanes and each contact's rhythm snooze; reminders are created on a contact and listed per vault.
- Contact and vault deletion, OAuth, templates management, imports and exports, offline data and a TUI are out of scope.
