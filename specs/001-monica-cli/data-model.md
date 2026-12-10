# Data model: Monica CLI (MVP)

The CLI keeps two things locally and nothing else. API records are not modelled here: their shape is the API's (`../monica/app/Http/Resources`), read through narrow types that ignore unknown fields.

## Configuration file

`config.toml` in the platform configuration directory (`MONICA_CONFIG_DIR` overrides it), mode 0600, written atomically.

```toml
active_profile = "personal"

[profiles.personal]
url = "https://my.monicahq.com"
vault = "9f1c…"            # optional, set by `vaults use`

[profiles.work]
url = "https://monica.dundermifflin.com"
```

| Field | Rule |
| --- | --- |
| profile name | `[a-z0-9_-]{1,32}`; `default` when none is given |
| `url` | `https`, or `http` on a loopback host; no user information, query or fragment; stored as its origin |
| `vault` | the id a 200 from `GET /vaults/{id}` confirmed |

Resolution order for each value: flag, then environment (`MONICA_PROFILE`, `MONICA_URL`, `MONICA_VAULT`), then the profile.

## Keychain entry

| Attribute | Value |
| --- | --- |
| service | `monica-cli` |
| user | instance origin, for example `https://my.monicahq.com:443` |
| secret | the API key |

`MONICA_API_KEY` replaces the entry for the whole process. Changing a profile's URL looks up a different entry, so a key never reaches another host.

## Request values

| Type | States | Serialized as |
| --- | --- | --- |
| `Patch<T>` | `Unchanged`, `Clear`, `Set(T)` | omitted, `null`, value |
| identifiers | `VaultId`, `ContactId`, `NoteId`, … | the API's string, transparent |
| `--input` document | any JSON object | sent byte for byte |

## Error

One enum at the edge of `main`, each variant carrying its exit code (research R1) and a sentence from the catalogue. A 422 keeps the API's `errors` map for `--json`.
