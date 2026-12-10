---
name: monica-cli
description: Read and change a person's Monica data (contacts, relationships, knowledge notes, life events, reminders, keep in touch) through the `monica` command line client, without a prompt, reading JSON and exit codes. Use when a task asks to look up, record or update something in Monica and the `monica` binary is installed.
---

<!--
SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
SPDX-License-Identifier: AGPL-3.0-or-later
-->

# Using Monica through `monica`

`monica` talks to Monica's public JSON API and to nothing else. It holds no rule of its own: what
Monica accepts or refuses, it accepts or refuses. Every request it sends is recorded in the
integration activity of the account, under the API key that sent it.

## Sign in through the environment

Set two variables and nothing is ever asked:

```sh
export MONICA_URL=https://my.monicahq.com   # or the address of a self hosted instance
export MONICA_API_KEY=...                   # never pass the key as an argument
```

- Use a key created for the CLI alone, named for example "Monica CLI" (Monica, under Security). The
  activity names a request by its key, so a key of its own keeps the CLI's requests apart from
  another tool's.
- There is no `--api-key` flag, and the key never appears in any output. Do not print it, log it or
  put it in a file.
- `MONICA_PROFILE` and `MONICA_VAULT` choose the profile and the vault. Environment variables win
  over the configuration file.
- `monica auth status --json` checks the key and says whom it belongs to. Exit code 3 means the key
  is missing or refused.

## Choose the vault

Every command about contacts, notes, life events, reminders or keep in touch works in one vault.

```sh
monica vaults list --json          # the vaults the key can read, with their ids
monica contacts list --vault <id>  # one command
export MONICA_VAULT=<id>           # every command of this session
```

Without a vault, a command fails with exit code 2 and says how to choose one. `monica vaults use
<id>` stores a default in the local profile; it changes nothing in Monica.

## Run every command like this

```sh
monica <command> --no-interaction --json
```

- `--no-interaction` turns any question into a failure with exit code 2 that names the flag to pass.
- `--json` prints the API's own answer on stdout, with a lone `data` wrapper removed. Read the
  fields Monica documents; the CLI renames nothing.
- stdout holds one JSON document, or nothing for a command that prints no data. Messages go to
  stderr. An empty list is a document whose `data` is `[]`.
- `--quiet` drops the confirmation on stderr. `--verbose` prints, on stderr, the method, path,
  status, duration and `X-Request-Id` of each request: the id names the request in the integration
  activity.

## Discover the commands and their options

```sh
monica --help
monica <group> --help                # for example: monica life-events --help
monica <group> <command> --help      # every flag, and one runnable example
```

Groups: `auth`, `profiles`, `vaults`, `contacts`, `relationships`, `knowledge`, `life-events`,
`reminders`, `keep-in-touch`. Flags carry the API's field names (`--first-name` for `first_name`).

## Read collections page by page

Lists answered with `{data, meta}` take `--page`, `--limit` (at most 100) and `--all`.

- Without `--all`, one page, as Monica answers it, with its `meta`.
- With `--all --json`, one JSON array of every record, written as pages arrive.
- Monica allows 60 requests a minute. Reads wait when Monica asks and retry; exit code 8 means the
  limit is still reached. Prefer a filter or a search to `--all` over a large vault.

## Send structured input

The commands that create or update contacts, relationships, life events and reminders, and
`contacts sections update`, take a JSON document with `--input`:

```sh
monica life-events create --input event.json
echo '{"title": null}' | monica life-events update <id> --input -
```

- The document is sent as the request body, byte for byte. It must be a JSON object.
- In an update, a key absent keeps the field, a key set to `null` empties it. Flags work the same
  way: a flag not given keeps the field, `--clear-<field>` empties it.
- `--input` and field flags cannot be mixed in one call (exit code 2).
- Notes take their Markdown with `--file <path>` or `--stdin`, sent unchanged.

## Handle errors by exit code

| Code | Meaning | What to do |
| --- | --- | --- |
| 0 | Success | |
| 1 | Unexpected error | Report it; do not retry blindly |
| 2 | Invalid command or arguments | Fix the call; read `--help` |
| 3 | Authentication failure | Check `MONICA_URL` and `MONICA_API_KEY` |
| 4 | Permission denied | The key may not do this; do not work around it |
| 5 | Not found | The id is wrong, or belongs to another account |
| 6 | Validation failure | Read `fields`, fix the values, send again |
| 7 | Network or server failure | See below before retrying a write |
| 8 | Rate limit reached | Wait, then retry |

Without `--json`, stderr carries one sentence naming what to do next. With `--json`, it carries
`{"error": {"code": <exit code>, "message": "...", "fields": {...}}}` instead, and stdout stays
empty. `fields` holds Monica's validation messages per field on a 422, `null` otherwise.

## Change data safely

- Read before you write: `show` the record, change only the fields the task names, and send only
  those.
- The CLI never retries a write. After exit code 7 on a create or an update, the change may or may
  not have happened: read the record or search for it before you send it again.
- A deletion asks for confirmation. In a script, pass `--yes` only when the task asks for that
  deletion of that record.
- Report what you changed with the ids Monica returned and its `links.web` address, which opens the
  page for the person. Never hand them `links.self`: it answers only to an API key.

## Avoid duplicate records

Before creating a contact, a relationship, a life event or a reminder, look for it:

```sh
monica contacts search "Pam Beesly" --json
monica relationships list <contact> --json
monica life-events list --contact <contact> --json
monica reminders list --json
```

Create only when nothing matches. If something close exists, update it or ask the person.

## Handle ambiguous contact matches

A search can answer several contacts for one name. Never pick one by guessing. Compare what the
task gives you (company, relationship, email) with what each record shows, and if more than one
still fits, ask the person, listing the candidates with their ids. Once a contact is chosen, use its
`id` in every later command.

## Work with templates and custom fields

Contacts are described by templates the account shapes for itself, so no field list is fixed.

- `monica contacts pages <contact> --json` lists the pages, sections and fields of a contact, with
  the section and field ids its values take.
- `monica contacts sections update <contact> <section> --input -` writes the values of one section:
  `{"fields": {"<field id>": <value>}}`.
- `monica contacts create --template-version <id>` creates a contact on another version of a
  template.
- A life event type can ask for fields of its own: `monica life-events types fields <type> --json`
  lists them, and their values go in the `fields` object of a `--input` document.

## Never invent an identifier

Take every id from an answer of Monica: a vault from `vaults list`, a contact from `contacts
search`, a relationship type from `relationships types list`, a life event type from `life-events
types list`, a section or field from `contacts pages` or `life-events types fields`. A made up id
fails with exit code 5 at best, and reaches the wrong record at worst.
