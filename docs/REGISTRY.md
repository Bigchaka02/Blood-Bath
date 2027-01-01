# The registry

The registry is the list of applications behind BloodBath: each one, the programs it replaces and how to install it. It is kept in this repository and changed through pull requests.

Nothing is published yet. The repository holds the first 113 apps, and no app has been scanned.

```
registry/apps/*.toml ──▶ Registry workflow ──▶ index.json ──▶ BloodBath app and command line
  one file per app        validates, resolves    attested       data files and API
                          releases and assets
```

| Path | What it holds |
|---|---|
| `registry/apps` | One manifest per application |
| `registry/claims` | What an application can do, with the project's words |
| `registry/features.toml` | The features claims can name |
| `registry/incumbents.toml` | The programs that applications replace |
| `registry/security.toml` | Pulled releases and accepted upstream changes |
| `registry/index.json` | The index built into a build from source |

## Manifests

Each application is a short TOML file:

```toml
name = "Example"
repository = "https://github.com/owner/example"
alternatives_to = ["jq"]
category = "terminal"
```

Description, license, releases and download files come from GitHub. Anomaly's own tools take their release from Anomaly's feed; they share one repository, so the stars shown for them are those of the whole Blood repository. Every field is in the [manifest reference](../CONTRIBUTING.md#manifest-reference), and [Add an app](../CONTRIBUTING.md#add-an-app) has the rules.

## What is checked

Manifests are data only: unknown fields are rejected and there is no field for scripts or commands. For every app the tool checks that:

- the repository exists and has an open-source license,
- the newest release has a file for it, and file matching is unambiguous,
- at least one download for Linux x86-64, Linux ARM64 or an Apple silicon Mac has a program [compiled by Blood](HOW-IT-WORKS.md#compiled-by-blood),
- claims are well formed.

A pull request that adds an app also goes through the [New app check](../CONTRIBUTING.md#how-a-new-app-is-checked). For what happens after an app is accepted, see the [security model](HOW-IT-WORKS.md#security).

## In the index

For each application the index stores what was found in each system's download: the file's name, each program it puts on PATH and whether Blood compiled it, and any other program in it that Blood did not compile. It also stores what the project's `package.blood` says the app [may use](../CONTRIBUTING.md#what-an-app-may-use). The language share, crate name and RustSec advisories that Rustyard's index carries are gone.

## Commands

```bash
bloodbath-registry validate registry          # offline: manifests, features, claims
bloodbath-registry check registry [<id>...]   # also GitHub and the downloads
bloodbath-registry inspect <file>             # offline: did Blood compile this program or archive?
bloodbath-registry build <registry-dir> <out.json> [--publish]   # makes the index
```

Run them as `cargo run -p bloodbath-core --bin bloodbath-registry -- <command>`. `check` uses `GITHUB_TOKEN` if set and does not ask VirusTotal. `build` asks VirusTotal about new releases with `VIRUSTOTAL_API_KEY`; with `--publish` it fails without the key.

## Reading the registry

The index and one record per app are meant to be published as [JSON data files](API.md#data-files), through the [REST API](API.md#rest-api) and the [MCP server](MCP.md).
