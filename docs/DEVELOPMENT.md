# Development

Details for working on BloodBath's code. Start with [CONTRIBUTING.md](../CONTRIBUTING.md#work-on-bloodbath) for the build commands and rules.

## Repository layout

| Path | What it is |
| --- | --- |
| `crates/core` | Registry, search, file matching and the install engine, plus `bloodbath-registry`, the tool that builds the index, `bloodbath-site`, which builds the website, and `bloodbath-compat`, the install tests. Shared by most of what is below ([architecture](architecture/README.md)). |
| `crates/bloodbath` | The CLI, the desktop app (iced) and the local MCP server |
| `crates/api` | Everything the API answers: REST endpoints and the remote MCP server |
| `crates/site-web` | What the website runs in the browser (search, filters, theme, downloads), compiled to WebAssembly |
| `crates/app-check` | The New app check: rules over a submitted app's source, and Claude reading it |
| `crates/xtask` | Project tasks, below |
| `worker` | The Cloudflare Worker that serves the website and the API ([worker/README.md](../worker/README.md)) |
| `registry` | App manifests, the programs they replace, and pulled releases |
| `.github` | The workflows, the issue forms and the scripts the workflows call ([Workflows](#workflows)) |
| `site` | The website's stylesheet, pictures, fonts, the OpenAPI file and `theme.js`, which sets a picked theme before the page is drawn |
| `packaging` | The `.deb` and `.rpm` builds. [packaging/README.md](../packaging/README.md) describes the release files |
| `tools` | `upstream/rebrand.py`, the name check below, and `brand`, which draws the artwork |

`cargo xtask` tasks:

- `set-version <version>`: writes a new version number.
- `packages`: builds the `.deb` and `.rpm` ([packaging/README.md](../packaging/README.md)).
- `e2e <path-to-bloodbath>`: searches for, installs, updates and removes real apps with a built BloodBath, and runs `transfuse`. It installs on Linux only; elsewhere it stops after the search. It downloads the apps and never starts an installed program. `replace` and `restore` are tried only when `CI` is set, as it is in the CI workflow, because they edit your shell profile. Set `BLOODBATH_HOME` to keep it away from your own installs.
- `site-web`: builds the website's browser code as WebAssembly: `site` for every page, and `home`, with the search, for the front page.
- `release-thanks <range>`: writes release notes that thank contributors from outside.

`python3 tools/upstream/rebrand.py --check .` fails when a RattleYard or Rustyard name is left outside the places that credit them. CI runs it.

## The API and WebAssembly

`crates/core/src/api.rs` defines the JSON that `--json`, `bloodbath mcp`, the website's data files and the Worker return. Other people's programs read it, so within `api::SCHEMA` fields are only added, never renamed or removed. Update `site/openapi.json` in the same change.

The Worker compiles `crates/core` to WebAssembly, so core must keep building with no network client and no processes:

```
cargo check -p bloodbath-core --lib --no-default-features --target wasm32-unknown-unknown
```

The Worker workflow is there to check it.

## Move to another address

The website and its API are at `https://hadeychaker.com/bloodbath`, for now. To move them to a domain of their own, or to another path:

1. Change the address in `SITE` in `crates/core/src/api.rs` (the `site!` macro), with no slash at the end. The pages' links and the API follow it.
2. Change the files that cannot read it:
   - `packaging/nfpm.yaml`, `site/install.sh`, `site/install.ps1`, `site/openapi.json` and `site/programs/NOTICES.txt`,
   - in `worker/wrangler.jsonc`, the two routes, their `zone_name` and `base_path` (empty on a domain of its own).
3. Run the test, which names what still disagrees:

   ```sh
   cargo test -p bloodbath-core --features site --test address
   ```
4. Change the documents that name the address. The test does not read them: `git grep hadeychaker` finds them.
5. In Cloudflare, give the token the new zone, make sure the new DNS record is proxied and [check that a server can reach it](guides/launch.md#check-that-a-server-can-reach-it).

Programs already released keep the old address, so move before the first release if you can.

## Dependencies

| Crate | Why |
| --- | --- |
| `iced` | The native UI. It draws with the GPU (wgpu) and falls back to software rendering (tiny-skia) ([PERFORMANCE.md](PERFORMANCE.md)). |
| `reqwest` with rustls | HTTPS |
| `serde`, `serde_json`, `toml` | Index, manifests, receipts |
| `clap` | The CLI |
| `sha2` | Checksums |
| `zip`, `tar`, `flate2`, `lzma-rust2` | Archives, in pure Rust |
| `dirs` | Platform folders |
| `image` | Logos, PNG and JPEG only |
| `frizbee` | Search that forgives typos |
| `libc` | A terminal for package managers to draw their progress on, and file permission checks, macOS and Linux only |
| `windows` | Start menu shortcuts, the user PATH and the entry in Installed apps, Windows only |

Tokio is not a direct dependency: background work in the app runs on short-lived threads.

## Workflows

The files are in `.github/workflows/`. Publishing, deploying, scheduled runs and the New app check of a pull request sleep until the repository variable `BLOODBATH_LIVE` is `true` ([decision 7](decisions/README.md#7-asleep-until-launch)). The website also needs `BLOODBATH_SITE`. Each workflow that sleeps can still be started by hand.

| Workflow | What it does | Before launch, by itself |
| --- | --- | --- |
| CI | Format, lints, tests, manifest validation, the name check, size and start-time budgets, `cargo xtask e2e` and the Linux packages on x86-64; tests of `bloodbath-core` and `bloodbath` on Linux ARM64 and macOS | Runs, all three |
| Dependencies | `cargo deny` | Runs on changes, not weekly |
| Workflows | Checks that actions are pinned to commits | Runs |
| Registry | Builds and publishes the index | Builds on pull requests, publishes nothing |
| New app check | [Checks a submitted app](../CONTRIBUTING.md#how-a-new-app-is-checked) | Sleeps |
| Compat | [Install tests](HOW-IT-WORKS.md#install-checks) | Sleeps |
| Release | Drafts a release | Sleeps |
| Site | Builds the website and the Worker, and deploys both to Cloudflare | Sleeps |
| Worker | Tests the Worker | Sleeps |

## Releases

Nothing has been released. The Release workflow builds for Linux x86-64, Linux ARM64 and Macs with Apple silicon (not signed or notarized), each on a machine of its own system, and puts the files and their checksums in a draft that a maintainer publishes by hand. [packaging/README.md](../packaging/README.md) lists them. The version is the one in `Cargo.toml`. It embeds the published index and fails without one. The [launch guide](guides/launch.md#10-make-the-first-release) has the steps for the first release.

### The embedded index

Every binary contains a registry index, so that a first start without a network shows the catalogue. `crates/core/build.rs` embeds the committed `registry/index.json`, which tests, development builds and builds from source use. To embed another one, set `BLOODBATH_INDEX` to its absolute path when building, as the Release workflow does with the published index.

## Detection tests

`crates/core/src/blood.rs` is tested against two real programs cut down to their headers and section tables (`crates/core/tests/data/elf`, one compiled by Blood and one not) and made-up ELF and Mach-O files. To check a whole file by hand, use `bloodbath-registry inspect <file>`.
