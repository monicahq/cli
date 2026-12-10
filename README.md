<!--
SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
SPDX-License-Identifier: AGPL-3.0-or-later
-->

# Monica CLI

`monica` is the command line client of [Monica](https://www.monicahq.com), the personal directory.
It reads and changes contacts, relationships, knowledge notes, life events, reminders and keep in
touch, from a terminal, a script or an AI agent.

It talks to Monica's public JSON API and to nothing else. It works with Monica Cloud and with a
self hosted instance, and it can do what the API key it is given can do, nothing more.

## Install

Every release publishes standalone binaries for macOS (arm64 and x86_64), Linux (arm64 and x86_64)
and Windows (x86_64), with their SHA-256 checksums and a build provenance attestation.

Download the archive of your platform from the [releases](https://github.com/monicahq/cli/releases),
check it, and put `monica` on your `PATH`. No runtime is needed.

```sh
sha256sum --check monica-cli-x86_64-unknown-linux-gnu.tar.xz.sha256
gh attestation verify monica-cli-x86_64-unknown-linux-gnu.tar.xz --repo monicahq/cli
```

To build it from source, with Rust installed:

```sh
cargo install --locked --git https://github.com/monicahq/cli
```

### Shell completion

Each release also carries the scripts (`monica.bash`, `_monica`, `monica.fish`). Or write them
with the CLI itself:

```sh
monica completions bash > ~/.local/share/bash-completion/completions/monica
monica completions zsh > "${fpath[1]}/_monica"
monica completions fish > ~/.config/fish/completions/monica.fish
```

## Sign in

1. In Monica, under Security, create an API key used by the CLI alone, named for example
   "Monica CLI". Monica records every request in the integration activity of the account under the
   key that sent it, so a key of its own keeps the CLI's requests apart from another tool's.
2. Run `monica auth login`. It asks whether you use Monica Cloud or your own instance, then for the
   key, without showing it. The key is checked against Monica, then stored in the keychain of your
   operating system (Keychain on macOS, Credential Manager on Windows, the Secret Service on
   Linux). It is never written to a file.
3. Choose the vault you work in: `monica vaults list`, then `monica vaults use <id>`.

`monica auth status` shows the instance, the profile, the vault and whom the key belongs to.
`monica auth logout` removes the key from the keychain; it does not revoke it in Monica.

### Without a keychain: scripts, servers and agents

Set the instance and the key in the environment. Nothing is asked and nothing is stored:

```sh
export MONICA_URL=https://my.monicahq.com
export MONICA_API_KEY=...
export MONICA_VAULT=<id>        # optional
export MONICA_PROFILE=work      # optional
```

There is no `--api-key` flag: an argument ends up in the shell history and in the process list.

### Several accounts

A profile holds an instance and a default vault. `monica auth login --profile work` creates one,
`monica profiles list` lists them, `monica profiles switch work` makes one active, and `--profile`
chooses one for a single command.

## Find the CLI's requests in Monica

Every request is recorded in the integration activity of the account, under the key that sent it.
`--verbose` prints, on stderr, the method, path, status and duration of each request with its
`X-Request-Id`, the identifier of its entry in that activity. A server error names it too, so the
request can be found.

## Commands

| Group | Commands |
| --- | --- |
| `auth` | `login`, `logout`, `status` |
| `profiles` | `list`, `switch <name>` |
| `vaults` | `list`, `show <id>`, `use <id>` |
| `contacts` | `list`, `search <query>`, `show <id>`, `create`, `update <id>`, `pages <id>`, `sections update <id> <section>` |
| `relationships` | `types list`, `list <contact>`, `create`, `delete <id> --contact <id>` |
| `knowledge` | `folders list`, `folders create`, `notes list`, `notes search <query>`, `notes show <id>`, `notes create`, `notes update <id>` |
| `life-events` | `types list`, `types fields <id>`, `list`, `show <id>`, `create`, `update <id>` |
| `reminders` | `list`, `list --upcoming`, `create --contact <id>`, `update <id> --contact <id>` |
| `keep-in-touch` | `list`, `snooze <contact> --until <date>` |
| `completions` | `bash`, `zsh`, `fish` |

`monica <group> <command> --help` lists every flag of a command and ends with an example.

```sh
monica contacts search "Dwight" --json
monica contacts create --first-name Jim --last-name Halpert
monica knowledge notes create --folder <id> --title "Dundies speech" --file speech.md
cat speech.md | monica knowledge notes update <id> --stdin
monica life-events create --type <id> --contact pam-beesly --date 2026-12-01 --description "Had lunch together"
monica reminders list --upcoming --days 30
monica keep-in-touch snooze jim-halpert --until 2026-12-14
```

### Options of every command

| Option | Effect |
| --- | --- |
| `--json` | Print the API's answer as JSON on stdout |
| `--profile <name>` | Use this profile instead of the active one |
| `--vault <id>` | Use this vault instead of the profile's default |
| `--no-interaction` | Never ask; fail with exit code 2 instead |
| `--quiet` | Print no confirmation |
| `--verbose` | Print each request on stderr, without its body or its key |
| `--no-color` | Draw nothing in colour or bold; `NO_COLOR` does the same |

Lists take `--page`, `--limit` and `--all`. With `--all`, records are written as each page
arrives. Create and update commands take a JSON document with `--input <file>`, or `--input -` for
stdin: a key set to `null` empties the field, a key left out keeps it.

### Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Success |
| 1 | Unexpected error |
| 2 | Invalid command or arguments, or a question that could not be asked |
| 3 | Authentication failure |
| 4 | Permission denied |
| 5 | Not found |
| 6 | Validation failure |
| 7 | Network or server failure |
| 8 | Rate limit reached |

## For AI agents

[SKILL.md](SKILL.md) explains how an agent uses the CLI: signing in through the environment, JSON
output, structured input, error handling, and how to change data without creating duplicates.

## Privacy

The CLI keeps nothing from Monica: no cache, no history, no temporary file. It sends no telemetry.
It accepts HTTPS only, except on a loopback address such as `localhost`, never follows a redirect,
and never prints the key.
See [SECURITY.md](SECURITY.md) to report a vulnerability.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

AGPL-3.0-or-later. See [LICENSES](LICENSES).
