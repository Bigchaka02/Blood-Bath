# MCP server for AI agents

BloodBath speaks the [Model Context Protocol](https://modelcontextprotocol.io), so agents can search the registry, find Blood alternatives and install apps. There are two servers.

| | Local: `bloodbath mcp` | Remote |
|---|---|---|
| **For** | Agents that run on your computer: Claude Code, Codex, Cursor | Agents that can't run programs: claude.ai, ChatGPT |
| **Transport** | stdio | Streamable HTTP |
| **Can install apps** | Yes, with your approval | No, read-only |
| **Needs** | BloodBath installed | Nothing |
| **Available** | Build BloodBath from source | Not deployed |

No catalogue is published online yet. The local server uses the one built into BloodBath. It lists only apps with a file for your computer; the remote server lists all.

## Local MCP server

Comes with BloodBath. With `bloodbath` [built](INSTALL.md) and on your PATH, add it to Claude Code:

```bash
claude mcp add bloodbath -- bloodbath mcp
```

For Codex, add this to `~/.codex/config.toml`:

```toml
[mcp_servers.bloodbath]
command = "bloodbath"
args = ["mcp"]
```

Any other client: run `bloodbath mcp` as a stdio MCP server.

| Tool | What it does | Changes your computer |
|---|---|---|
| `search` | Search the registry. A program name (`grep`) finds what replaces it. Words that name a feature rank by it. Takes `os_only`, `gui`, `kind` and `license`, and [features](#features) in `need`, `without` and `include_unknown`. | No |
| `info` | One app: what it replaces, platforms, license, [features](API.md#features), release files with SHA-256, and what installing would do here. | No |
| `list_features` | The features apps can be searched and compared by, for one `category` or all. | No |
| `resolve_features` | How search reads words such as "terminal with gpu rendering and vi mode" as features, without searching. | No |
| `compare_apps` | 2 to 8 apps, by id, name or program, side by side on features. | No |
| `list_installed` | Apps BloodBath manages, with available updates. | No |
| `transfuse` | Programs on this computer that have a Blood alternative. | No |
| `install` | Install an app the user asked for. | Yes |
| `update` | Update an app BloodBath installed. | Yes |
| `uninstall` | Remove an app BloodBath installed. | Yes |

Each change needs your approval. The server refuses downloads without a checksum and anything that needs administrator rights, and returns the command for you to run yourself instead. The full rules are in [How BloodBath works](HOW-IT-WORKS.md#for-ai-agents).

## Remote MCP server

A read-only server at `https://hadeychaker.com/bloodbath/api/mcp`, for now. It is not deployed, so that address does not work yet. It is not listed in any MCP registry.

| Tool | What it does |
|---|---|
| `search_apps` | Search the registry. A program name finds what replaces it. Takes `os`, `category`, `os_only`, `gui`, `kind` and `license`, and [features](#features) in `need`, `without` and `include_unknown`. |
| `get_app` | One app with its release files, its [features](API.md#features) and where each claim comes from (`feature_evidence`). |
| `find_alternatives` | A program by name or alias, with its Blood alternatives. |
| `list_categories` | The categories and how many apps each has. |
| `list_features` | The features apps can be searched and compared by, for one `category` or all. |
| `resolve_features` | How search reads words as features, without searching. |
| `compare_apps` | 2 to 8 apps, by id, side by side on features. |

It runs on the same Cloudflare Worker as the [REST API](API.md).

## Blood and access

App records carry `blood` (`all`, `partly` or `null`) and `access` (`status`, `label`, `note`, `evidence`; `null` for libraries and frameworks), as in the [REST API](API.md#blood-and-access-fields). Both servers tell agents to pass on the label and note as they are: full access is common, and unknown is not the same as full. The label is what the project's `package.blood` says; BloodBath has not repeated the compiler's check, and it is not a sandbox. An install plan shows the note unless the status is `limited`. On a processor older than x86-64-v3 the plan carries [a warning](HOW-IT-WORKS.md#processor).

## Features

Both servers search and compare apps by feature, the same way. Turning words into features is deterministic: the words are matched against the feature names and aliases in the registry. BloodBath calls no AI model or other service to do it. [How BloodBath works](HOW-IT-WORKS.md#search) has the rules.

- `resolve_features` shows how the user's words read: `features` they name, `without` for features they ask to leave out ("without ai"), and `other_words`. Empty `text` gives empty lists. A query that is exactly a program's name names no features.
- In a search, words that name a feature already rank apps: those known to have it higher, and those known to lack it or only planning it lower. `features.read` lists them. Features the words ask to leave out are in `features.read_without`, and apps known to have them rank lower. Neither leaves an app out.
- `need` is strict: only apps known to have every needed feature, at least in part, are listed. For `limited-access`, in part is not enough. Both servers tell agents to put feature words in `query` and use `need` only when the user insists. `without` leaves out apps known to have a feature. Both take ids, names or aliases as a JSON array, at most 10 each, and cannot name the same feature. `query` may be empty when `need` is given.
- An app with no claim yet for a needed feature is unknown, not missing. It is left out and counted in `features.unknown_left_out`, and with `include_unknown: true` it is listed after the others.
- Each result has `coverage` when features were asked for: the ids it `has`, has `partly`, `lacks`, has `planned`, or that are `unknown`. The local server reads claims for this computer's system, the remote one for `os` when it is given.
- `compare_apps` takes up to 30 `features`, or compares every feature any of the apps has a claim for. A `null` state means unknown. Each cell's `evidence` links the project's own page, and `checked` is `null` until a person has checked the claim.
- `need`, `without`, `apps` and `features` are JSON arrays of strings. Blank items are dropped before counting. Both servers refuse a bare string, and `compare_apps` with fewer than 2 different apps, with a JSON-RPC error (-32602).
- A name that is not a feature is refused with the closest ids. The local server answers with a JSON-RPC error (-32602); the remote server returns a tool result with `isError`.

The records are the same as the REST API's: see [Features](API.md#features).
