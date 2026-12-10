<!--
SPDX-FileCopyrightText: 2016-2026 Monica Team and contributors <https://github.com/monicahq/monica/graphs/contributors>
SPDX-License-Identifier: AGPL-3.0-or-later
-->

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.webp">
    <img alt="Monica CLI" src="assets/banner-light.webp" width="75%">
  </picture>
</p>

<p align="center">
  <em>Your life, one command away.</em>
</p>

<hr />

<p align="center">
  <a href="https://github.com/monicahq/cli/releases"><img src="https://img.shields.io/github/v/release/monicahq/cli?style=flat-square" alt="Release"></a>
  <a href="https://github.com/monicahq/cli/releases"><img src="https://img.shields.io/github/downloads/monicahq/cli/total?style=flat-square" alt="Downloads"></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/built_with-Rust-orange?style=flat-square&logo=rust" alt="Rust"></a>
  <a href="https://github.com/monicahq/cli/tree/main/LICENSES"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue?style=flat-square" alt="License"></a>
</p>

<p align="center">
  <a href="https://monicahq.com">Website</a> ·
  <a href="https://my.monicahq.com/docs">Documentation</a> ·
  <a href="https://github.com/monicahq/cli/releases">Releases</a> ·
  <a href="https://github.com/monicahq/cli/issues">Issues</a>
</p>

[Monica](https://monicahq.com) is an open-source personal CRM and knowledge base that helps you remember the people, moments and things that matter in your life.

Monica CLI brings all of this to your terminal.

**For humans.** Find a friend, capture a memory, look up a note or see who you haven't talked to in a while. Without leaving your terminal.

**For developers.** Build scripts and automations around your personal data using a predictable command-line interface.

**For AI agents.** Give your agents access to a persistent personal memory that you own and control.

Written in Rust. Open source. No telemetry. Works with Monica Cloud and self-hosted instances.

## Quick start

Download the binary for your platform from the [latest release](https://github.com/monicahq/cli/releases).

Monica CLI targets macOS, Linux and Windows. No additional runtime is required.

Alternatively, install from source:

```bash
cargo install --locked --git https://github.com/monicahq/cli
```

Create a dedicated API key in your Monica security settings, then sign in:

```bash
monica auth login
monica vaults list
monica vaults use <id>
```

You're ready to go.

```bash
monica contacts list
```

## People

Life is about people. Your terminal can help you remember them.

Search your contacts, explore their information, add someone you've just met, or manage relationships between people.

```bash
monica contacts search "Pam"
monica contacts show <id>
monica contacts create --first-name Jim --last-name Halpert
monica relationships list <contact>
```

Monica supports customizable contact templates, so your personal directory can be as simple or as detailed as you need it to be.

<!-- Add a terminal demo of contact search and contact details. -->

## Knowledge

A little piece of your brain, accessible from anywhere.

Keep personal notes, document things you've learned, organize information into folders and retrieve it whenever you need it.

```bash
monica knowledge notes search "Japan"
monica knowledge notes show <id>
monica knowledge folders list
```

Already writing Markdown in your favorite editor? Send it straight to Monica.

```bash
monica knowledge notes create \
  --folder <id> \
  --title "Things to remember about Japan" \
  --file japan.md
```

Or use standard input:

```bash
cat japan.md | monica knowledge notes update <id> --stdin
```

<!-- Add a terminal demo of finding and reading a knowledge note. -->

## Life events

Life happens. Remember it.

Record a dinner with friends, a family vacation, a conversation or an important milestone.

```bash
monica life-events types list

monica life-events create \
  --type <id> \
  --contact <id> \
  --date 2026-12-01 \
  --description "Had a lovely lunch together"
```

Build a history of your life, one memory at a time.

## Stay in touch

Good relationships take attention. Monica helps you remember.

See who you should reconnect with, check upcoming reminders or postpone a reminder to get back in touch.

```bash
monica keep-in-touch list
monica reminders list --upcoming --days 30
monica keep-in-touch snooze <contact> --until 2026-12-20
```

<!-- Add a terminal demo of upcoming reminders and keep-in-touch. -->

## Made for your terminal

Monica CLI is designed to work with the tools you already use.

- Human-readable output for interactive use.
- JSON output for scripts and automation.
- Standard input for structured data and Markdown.
- Predictable exit codes.
- Non-interactive execution.
- Shell completions for Bash, Zsh and Fish.
- Multiple accounts, profiles and vaults.

Use Monica alongside your favorite Unix tools:

```bash
monica contacts search "Pam" --json | jq .
```

Or retrieve an entire collection:

```bash
monica contacts list --all --json > contacts.json
```

Explore everything the CLI can do:

```bash
monica --help
monica contacts --help
monica knowledge notes create --help
```

## Give your AI agents a memory

AI agents come and go. Your personal data shouldn't.

Monica provides a place to store personal context independently of any AI provider: your relationships, preferences, memories and knowledge.

With Monica CLI, agents can retrieve that information and update it through the same interface you use.

An agent could help you:

- Prepare for a dinner with an old friend.
- Remember the names of someone's children.
- Retrieve personal preferences before making suggestions.
- Record meaningful events from a conversation.
- Find something you documented months ago.

Monica CLI supports non-interactive execution, structured input and machine-readable output.

```bash
monica contacts search "Pam Beesly" --json --no-interaction
```

Authentication can be provided through environment variables, making the CLI suitable for headless environments.

See [SKILL.md](SKILL.md) for instructions on connecting an agent to Monica, discovering commands and handling personal data safely.

**Your memory belongs to you, not to your AI provider.**

## Your data. Your server. Your choice.

Monica CLI works with both [Monica Cloud](https://monicahq.com) and self-hosted Monica instances.

It communicates directly with your chosen Monica instance through its public API.

- No telemetry or analytics.
- No local cache of your personal data.
- API credentials stored in your operating system's keychain when signing in interactively.
- HTTPS required for remote instances.
- Requests recorded in Monica's integration activity.
- Access restricted to the permissions of your API key.

The CLI is not an AI service. It does not send your personal data to an AI provider on its own.

For security concerns, see our [security policy](SECURITY.md).

## Installation and documentation

| Resource                                             | Description                     |
| ---------------------------------------------------- | ------------------------------- |
| [Releases](https://github.com/monicahq/cli/releases) | Download standalone binaries    |
| [Monica documentation](https://my.monicahq.com/docs) | Learn how Monica works          |
| [Agent skill](SKILL.md)                              | Use Monica with AI agents       |
| [Contributing](CONTRIBUTING.md)                      | Build and contribute to the CLI |
| [Security](SECURITY.md)                              | Report security vulnerabilities |

Every release is designed to include SHA-256 checksums and build provenance attestations.

## Part of the Monica ecosystem

Monica is more than a command-line tool.

- [Monica](https://github.com/monicahq/monica) — the open-source application.
- [Monica CLI](https://github.com/monicahq/cli) — your personal data in the terminal.
- [Monica Cloud](https://monicahq.com) — Monica without running your own server.

Different ways to access the same personal data.

## Contributing

Monica is built by people who believe that technology should help us live better lives and build better relationships.

Bug reports, ideas, documentation improvements and code contributions are welcome.

Read our [contributing guide](CONTRIBUTING.md) to get started.

## Contributors

Thank you to everyone helping make Monica better.

<a href="https://github.com/monicahq/cli/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=monicahq/cli" alt="Monica CLI contributors" />
</a>

## License

Monica CLI is open-source software licensed under the [GNU Affero General Public License v3.0 or later](LICENSES/AGPL-3.0-or-later.txt).

---

<p align="center">
  <em>A little software for a big thing: life.</em>
</p>

<p align="center">
  Made by the <a href="https://github.com/monicahq">Monica community</a>.
</p>
