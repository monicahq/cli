# Contract: commands and the endpoints they call

Paths are under `/api/v1`. `{v}` is the vault from `--vault`, `MONICA_VAULT` or the profile. **P** marks a paged command (`--page`, `--limit`, `--all`). **I** marks one accepting `--input <file>|-`. **Y** marks one asking for confirmation (`--yes`).

| Command | Method and path | Notes |
| --- | --- | --- |
| `auth login [--profile]` | `GET /me` | stores the key only after a 200 |
| `auth logout [--profile]` | none | deletes the keychain entry only |
| `auth status` | `GET /me` | instance, profile, vault, name; never the key |
| `profiles list`, `profiles switch <name>` | none | local configuration |
| `vaults list` **P** | `GET /vaults` | |
| `vaults show <id>` | `GET /vaults/{id}` | |
| `vaults use <id>` | `GET /vaults/{id}` | writes the id to the profile after a 200 |
| `contacts list [--filter] [--sort]` **P** | `GET /vaults/{v}/contacts` | |
| `contacts search <query>` **P** | `GET /vaults/{v}/contacts?query=` | |
| `contacts show <id>` | `GET /vaults/{v}/contacts/{id}` | |
| `contacts create` **I** | `POST /vaults/{v}/contacts` | name flags, `--template-version` |
| `contacts update <id>` **I** | `PUT /vaults/{v}/contacts/{id}/name` | |
| `contacts pages <id>` | `GET /vaults/{v}/contacts/{id}/pages` | section and field ids |
| `contacts sections update <id> <section>` **I** | `PUT /vaults/{v}/contacts/{id}/sections/{section}` | input only |
| `relationships types list` **P** | `GET /relationship-types` | |
| `relationships list <contact>` **P** | `GET /vaults/{v}/contacts/{c}/relationships` | |
| `relationships create` **I** | `POST /vaults/{v}/contacts/{c}/relationships` | `--contact`, `--related-contact`, `--type`, `--holds-role-a` |
| `relationships delete <id> --contact` **Y** | `DELETE /vaults/{v}/contacts/{c}/relationships/{id}` | |
| `knowledge folders list` | `GET /vaults/{v}/knowledge/folders` | |
| `knowledge folders create --name` | `POST /vaults/{v}/knowledge/folders` | |
| `knowledge notes list [--folder]` | `GET /vaults/{v}/knowledge/notes` | |
| `knowledge notes search <query>` | `GET /vaults/{v}/knowledge/search` | notes and lists, as the API answers |
| `knowledge notes show <id>` | `GET /vaults/{v}/knowledge/notes/{id}` | human mode prints the body bytes only |
| `knowledge notes create` | `POST /vaults/{v}/knowledge/notes` | `--folder`, `--title`, `--file` or `--stdin` |
| `knowledge notes update <id>` | `PUT /vaults/{v}/knowledge/notes/{id}` | same flags, all optional |
| `life-events types list` **P** | `GET /life-event-types` | |
| `life-events types fields <id>` | `GET /life-event-types/{id}/fields` | |
| `life-events list` **P** | `GET /vaults/{v}/life-events` | `--contact`, `--type`, `--slice` |
| `life-events show <id>` | `GET /vaults/{v}/life-events/{id}` | |
| `life-events create` **I** | `POST /vaults/{v}/life-events` | see research R10 |
| `life-events update <id>` **I** | `PUT /vaults/{v}/life-events/{id}` | |
| `reminders list` **P** | `GET /vaults/{v}/reminders` | `--about` |
| `reminders list --upcoming [--days]` **P** | `GET /vaults/{v}/reminder-occurrences?category=upcoming` | |
| `reminders create --contact` **I** | `POST /vaults/{v}/contacts/{c}/reminders` | `--name`, `--starts-on`, `--cadence`, `--interval`, `--time`, `--timezone` |
| `reminders update <id> --contact` **I** | `PUT /vaults/{v}/contacts/{c}/reminders/{id}` | |
| `keep-in-touch list [--view]` **P** | `GET /vaults/{v}/keep-in-touch` | |
| `keep-in-touch snooze <contact> --until` | `PUT /vaults/{v}/contacts/{c}/rhythm/snooze` | |
| `completions <shell>` | none | bash, zsh, fish |

## Input and output

- `--input` sends the JSON document as the request body, unchanged: a key present with `null` clears, a key absent keeps. Flags given with `--input` are refused (exit 2) so one request has one source.
- `--json` prints the API body with a lone `data` wrapper removed; `--all --json` prints a JSON array of records.
- Errors go to stderr as one sentence naming what to do next, and a 5xx names the `X-Request-Id`; with `--json`, also as `{"error":{"code":<exit>,"message":"…","fields":{…}}}` on stderr, `fields` carrying the API's 422 `errors`.
