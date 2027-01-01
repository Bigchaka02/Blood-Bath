# Architecture

One Rust workspace, forked from [RattleYard](https://github.com/Bigchaka02/RattleYard), itself a fork of [Rustyard](https://github.com/rustyardorg/rustyard). The registry tool turns manifests into one index file. The app, the command line, the website and the API all read that file and share the same code to search it.

## Crates

| Crate | What it is | Built on `core` |
|---|---|---|
| `crates/core` | Registry types, search, file matching, the install engine, replace, Transfuse and the records scripts read. Also the programs `bloodbath-registry` (builds the index), `bloodbath-site` (builds the website) and `bloodbath-compat` (install tests) | |
| `crates/bloodbath` | The command line, the desktop app (iced) and the local MCP server | Yes |
| `crates/api` | The REST API and remote MCP server, as plain functions | Yes |
| `worker` | The Cloudflare Worker that serves the website's files and, through `crates/api`, the API. Its own workspace | Through `api` |
| `crates/site-web` | What the website runs in the browser, as WebAssembly | Yes |
| `crates/app-check` | The New app check's fixed rules and source review | No |
| `crates/xtask` | Project tasks | Yes |

## From a manifest to an installed app

```mermaid
flowchart LR
  M["registry/apps and claims"] --> B["bloodbath-registry build"]
  G["GitHub: repository, release, files"] --> B
  F["Anomaly's release feed"] --> B
  B --> I["index.json"]
  I --> C["app and command line"]
  I --> S["website and data files"]
  S --> A["API and remote MCP"]
  C --> P["plan"]
  P --> X["download, check, unpack"]
  X --> R["receipt"]
```

Nothing is published yet, so the arrows into the index and from the index outward describe what happens once it is.

| Stage | What happens | Code |
|---|---|---|
| Read the manifest | Parsed and validated. Unknown fields are refused. Claims are checked against `features.toml` | `core`: `manifest.rs`, `features.rs` |
| Look it up | Repository, license, funding, newest release, which file each platform gets, and the project's `package.blood`, with the files around it that can allow native code | `bloodbath-registry`: `resolve.rs`, `release_files.rs`; `core`: `assets.rs`, `access.rs`, `anomaly.rs` |
| Check it is Blood | Each platform's file is downloaded, its programs are read, not run, and VirusTotal is asked | `bloodbath-registry/compiled.rs`, `core/blood.rs` |
| Check the build and hold changes | Where the files were built; suspicious upstream changes keep the previous release | `verified.rs`, `reconcile.rs` |
| Publish | One `index.json`. A copy of the committed one is built into the program | `bloodbath-registry/build.rs`, `core/build.rs` |
| Plan | What would be done, with the notes to show first. Refuses what cannot run here | `core/install/plan.rs` |
| Install | Download, checksum, safe unpacking, placing files | `core/install`, `archive.rs` |
| Remember | A receipt of every file, so uninstall removes only those | `core/receipts.rs` |

[How BloodBath works](../HOW-IT-WORKS.md) covers behaviour in detail.

## The Blood-specific code

### Files of its own

| File | What it does |
|---|---|
| `crates/core/src/blood.rs` | Says whether a program was compiled by Blood, from its bytes |
| `crates/core/src/access.rs` | Reads `package.blood` and turns it into one of four access labels and its note |
| `crates/core/src/anomaly.rs` | Reads Anomaly's release feed |
| `crates/core/src/bin/bloodbath-registry/compiled.rs` | The registry's and New app check's "Compiled by Blood", and `inspect` |
| `crates/core/tests/data/elf/` | Real programs cut down, for the tests |
| `crates/core/src/credits.rs` | Who makes BloodBath and what it is based on |
| `tools/upstream/rebrand.py` | Fails when a name of RattleYard or Rustyard is left where it does not belong |
| `tools/brand/` | Draws the artwork |

### Other files that hold Blood rules

| File in `crates/core/src` | The rule |
|---|---|
| `platform.rs` | The three platforms apps are offered on, and whether the processor is x86-64-v3 |
| `install/plan.rs` | The old-processor warning and the access note |
| `features.rs` | The `limited-access` feature is answered from the access label |
| `registry.rs` | Stores what was found in each download; the language share and RustSec fields are gone |
| `api.rs` | The `blood` and `access` fields |
| `manifest.rs`, `pkgmgr.rs` | The `anomaly` and `package` fields; no Cargo packages |

The command line, window and website show the labels, and `crates/app-check` reads Blood source files.

Why the tree is a fork, and what was chosen for Blood: [decisions](../decisions/README.md).
