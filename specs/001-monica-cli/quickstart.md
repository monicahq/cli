# Quickstart: validating the Monica CLI (MVP)

Prerequisites: a Monica instance with monicahq/monica#8182 and the G2 change of [research.md](research.md), an API key of the client kind "Personal script" used by the CLI alone, and a vault holding Michael Scott and Dwight Schrute.

## 1. The suite (no network)

```sh
cargo nextest run --all-features --locked
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo deny check && reuse lint
```

Expected: all green on macOS, Linux and Windows in CI.

## 2. Sign in and pick a vault (US1)

```sh
monica auth login --profile scranton        # choose self hosted, paste the key
monica auth status                           # instance and name, never the key
monica vaults list && monica vaults use <id>
MONICA_API_KEY=wrong monica vaults list; echo $?   # 3
```

## 3. Contacts and relationships (US2)

```sh
monica contacts search "Schrute" --json | jq '.data[].id'
monica contacts create --first-name Jim --last-name Halpert
monica contacts pages <jim> --json           # section and field ids
echo '{"fields":{"<field>":"Sales"}}' | monica contacts sections update <jim> <section> --input -
monica relationships create --contact <jim> --related-contact <dwight> --type <id>
monica relationships delete <id> --contact <jim> --no-interaction; echo $?   # 2
```

## 4. Notes, life events, reminders, keep in touch (US3, US4)

```sh
monica knowledge notes create --folder <f> --title "Beet farm" --file farm.md
monica knowledge notes show <id> | cmp - farm.md   # no output
monica life-events create --type <t> --contact <jim> --date 2026-12-01 --description "Had lunch together"
monica reminders list --upcoming --days 30
monica keep-in-touch list && monica keep-in-touch snooze <jim> --until 2027-01-15
```

## 5. Agent run (US5)

```sh
monica contacts list --all --json --no-interaction < /dev/null | jq length
```

Expected: valid JSON on stdout, nothing else; the account log in Monica shows each change with source "API" and the key's name, and the integration activity lists every request under that key, each matching the `X-Request-Id` that `--verbose` printed (SC-007).
