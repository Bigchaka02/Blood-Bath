# Contributing

BloodBath has not launched. This guide says how adding an app and changing the code work, and what will run once it launches.

| I want to | Go to |
| --- | --- |
| Add an app | [Add an app](#add-an-app) |
| Check a program before submitting it | [Inspect your program](#inspect-your-program) |
| Know what the access label means | [What an app may use](#what-an-app-may-use) |
| Say what an app can do | [Say what an app can do](#say-what-an-app-can-do) |
| Look up a manifest field | [Manifest reference](#manifest-reference) |
| Change BloodBath's code | [Work on BloodBath](#work-on-bloodbath) |
| Pull a bad release (maintainers) | [Maintainers](#maintainers) |

## Add an app

### Rules

| Rule | Detail |
| --- | --- |
| Open source | A public GitHub repository with an open-source license |
| Download | A release with a download for Linux x86-64, Linux ARM64 or a Mac with Apple silicon: a `.tar.gz`, `.tar.xz`, `.zip` or the program itself |
| Built by Blood | A program it puts on PATH was compiled by Blood. If any program in the download was not, the app is labelled **Partly Blood** |
| One app per repository | Except Anomaly's own tools, which come from [Anomaly's feed](#anomalys-tools) |
| Data only | A manifest has no commands or scripts |

Blood is recognised from the released program, not from GitHub's language list: Blood leaves [two signs](docs/HOW-IT-WORKS.md#compiled-by-blood) in Linux and Mac programs ([decision 2](docs/decisions/README.md#2-recognise-blood-from-the-program)). Windows programs and WebAssembly are not looked at, so Windows downloads are not offered, and neither are downloads for Intel Macs.

The registry downloads each system's file and reads its programs without running them. A file it cannot open (an AppImage, `.deb`, `.rpm`, `.dmg`, `.pkg` or another format), or with no program that Blood compiled for that system, is left out. So a Mac app released only as a `.dmg` is not offered. The app is refused when:

- no file is left. A package manager package does not count,
- a program in it has a name BloodBath does not accept,
- one file is picked for two systems and Blood compiled it for only one of them. Say which with [`arches`](#platform-overrides).

A download that unpacks to more than 1 GiB, or a program over 256 MB, gets no answer, so that release is not offered. An app that was already listed keeps its previous release when a new one fails, and a maintainer is told. A `library` or `framework` is never installed, so it is not checked this way.

### Steps

1. Create `registry/apps/<id>.toml`. The file name is the app's id: lowercase letters, digits, `-`, `_` or `.`.

   ```toml
   name = "Example"
   repository = "https://github.com/owner/example"
   alternatives_to = ["jq"]
   category = "terminal"
   ```

   That is all most apps need. Description, license, stars, releases and download files come from GitHub.

2. Check it:

   ```bash
   GITHUB_TOKEN=... cargo run -p bloodbath-core --bin bloodbath-registry -- check registry <id>
   ```

   `check` does not ask VirusTotal.

3. Open a pull request.

The tool also rejects unknown fields, an app that is already listed, more than one release file that could match a platform (fix that with an [`asset_pattern`](#platform-overrides)) and an app with no way to install it.

BloodBath offers the latest stable release, the one GitHub marks as Latest. Pre-releases and drafts are never offered.

### Inspect your program

`inspect` says what the registry would find in a program or archive on your computer. It works offline and runs none of the programs.

```bash
cargo run -p bloodbath-core --bin bloodbath-registry -- inspect <file>
```

It takes a program, or a `.tar.gz`, `.tar.xz` or `.zip`. For each Linux or Mac program it prints `compiled by Blood` or `not compiled by Blood`, and it fails when none is. The file cannot show whether C code was linked into a Blood program. `inspect` also reads formats by content, so check that your release file is one of those [the registry can open](#rules).

### How a new app is checked

The check is inherited from Rustyard and adapted to Blood. It has not run for BloodBath. **The first apps have not been through VirusTotal, a source review or a sandbox.** A maintainer can start it by hand on listed apps, and [the launch](docs/guides/launch.md#3-check-the-apps) does that before anything is public. Pull requests are checked once BloodBath is launched.

A pull request that adds an app is checked in this order:

1. the checks in the table below that cost nothing,
2. VirusTotal and the sandbox run,
3. the source review by Claude, only once every other check is clear,
4. a person merges it.

"Clear" means no check failed, is still waiting, did not finish or needs a maintainer. A note does not hold the source review back. When a check needs a maintainer, the review waits until a maintainer accepts it.

| Check | What it looks at | Can stop a listing |
| --- | --- | --- |
| Compiled by Blood | The programs in each system's download. If some are not Blood's, or only the text of Blood's runtime shows it, a maintainer decides | Yes, when none is |
| Provenance | Where each release file came from | No |
| Publisher | The age and track record of the account that owns the repository (new projects) | No |
| VirusTotal | Each file offered, for every new app | Yes |
| Red flags | Fixed rules over the source, such as credential stores named in code that sends data out, or a compiled file kept in the repository | No |
| Sandbox run | The Linux x86-64 programs, run with no network and fake credentials. An app with no Linux x86-64 download is not run | No |
| Source review | Claude reads the source at the release tag for signs of malware | Yes |

Anomaly's feed does not say which source a release was built from, so for those tools a maintainer decides.

On VirusTotal a file is **clean** when Microsoft Defender finds nothing and at most two other engines flag it. It is **flagged** when Defender flags it or more than two other engines do. In this check, a file that only Defender flags goes to a maintainer, and any other flagged file fails. The registry also refuses a flagged release, so listing one that only Defender flags needs an [`[[accept]]`](#maintainers) with the file's `sha256`. The version alone is not enough.

What does not stop a listing is noted for the reader and the maintainer. The checks read the source and download the files. None of them builds the code.

A repository is **established** when it has 1,000 or more stars, or 100 or more stars and is at least 6 months old. Every other app is labelled **New project**. After an app is listed, each new release of it is offered only once VirusTotal has scanned its files and they are clean, as above.

### Verified build

BloodBath shows a **Verified build** badge when every file it downloads came from GitHub Actions in the app's own repository: GitHub attests the build, or GitHub Actions uploaded the file from a tag on the default branch. Without it an app is still listed, labelled **Unverified build**. A repository with at least 10,000 stars that is more than a year old is labelled **Large repo** instead. To get the badge, build release files in GitHub Actions and attest them with [`actions/attest-build-provenance`](https://github.com/actions/attest-build-provenance).

A verified build says where a file came from. It says nothing about what the program does.

## What an app may use

A Blood project can limit what its programs may reach with the `caps` list in its `package.blood`, and Blood's compiler checks that limit. The registry reads the file at the release's tag and shows what it says. Nobody writes this label by hand ([decision 5](docs/decisions/README.md#5-an-access-label-read-from-the-project)).

| Label | What the project's `package.blood` says |
| --- | --- |
| Limited access | It sets `caps` without `Process`, has no `ffi`, gives no dependency `allow_ffi` and uses no other package of its own project, and every program in the download is Blood's |
| Partly limited | It sets `caps`, but one of those does not hold, or native code is approved elsewhere in the project |
| Full access | It sets no `caps`. That is common, and not a sign of anything bad |
| Access unknown | BloodBath could not read it, or does not understand what is written, such as a raw string. This includes apps from Anomaly's feed |

Native code may also be approved outside the app's own file: in a `workspace.blood` beside it or in a folder above, or in the `package.blood` beside that `workspace.blood`, such as the one at the root. The registry reads those too, and such an app is Partly limited. A dependency counts as a package of the same project unless its `source` is `.Blood` or `.Git`.

The label is **not a sandbox**, and BloodBath does not repeat the compiler's check. It never blocks an install. Only applications have one.

When the program is not made by the package in the top folder, name its file in the manifest with `package = "path/package.blood"`.

## Say what an app can do

Search and app pages can show features, such as Vim keybindings, with the project's own words as proof.

- The features are listed in [`registry/features.toml`](registry/features.toml).
- What one app has goes in `registry/claims/<id>.toml`.

One feature, `limited-access`, is answered by the [access label](#what-an-app-may-use). A claim file may not name it.

### Write a claim

```toml
[gitignore-aware]
state = "yes"
source = "extracted"
evidence = "https://github.com/owner/example/blob/<commit>/README.md"
quote = "The exact words from that page."
```

| Field | What to write |
| --- | --- |
| `state` | `yes`, `partial`, `plugin` (with a plugin for the app), `planned` or `no` |
| `source` | `extracted` for words read from the project's pages, by you or by an AI. `author` when you make the app. `upstream` for the project's own metadata, such as its GitHub topics or description. `maintainer` is for BloodBath's maintainers |
| `evidence` | An https page in the app's GitHub repository, or on a site listed in `sites`, at most 300 characters. Link to a commit rather than a branch |
| `quote` | The words on that page, word for word, on one line of at most 240 characters. Needed unless `source = "maintainer"`. A `no` always needs one |
| `checked` | The day a person opened the page and agreed, as `YYYY-MM-DD`. Leave it out otherwise |
| `note` | Optional: one plain line of at most 240 characters |
| `os` | Optional: the systems it holds on when not all (`windows`, `macos`, `linux`) |
| `sites` | Optional, at the top of the file: the project's own sites that evidence may be on, each `https://` and a host with no path. Shared code hosts do not count |

Rules:

- **Quote exactly.** Don't reword, and don't quote another project or a review.
- **Match the description.** The quote must say the app has the feature as `features.toml` describes it.
- **Unknown is never "no".** Leave a feature out when you don't know. A `no` needs a quote where the project says so.
- **Partial, not yes,** for a feature that is experimental, off until you turn it on, or reached only through a separate program (add a `note`). `plugin` is only for plugins the app itself loads.
- **AI-drafted claims are welcome** when every quote is exact. A claim says "not checked" until a person opens its page and sets `checked`.

### Draft claims from a README

The registry tool can draft claims. It uses no AI: it looks for sentences in the app's README and GitHub topics that name a feature the way search reads them.

```bash
GITHUB_TOKEN=... cargo run -q -p bloodbath-core --bin bloodbath-registry -- suggest registry registry/index.json <id>...
```

It prints drafts as TOML. `--write` adds them to the end of `registry/claims/<id>.toml`. Drafts are a start, not claims: some use a feature's word in another sense. Open the page, read each sentence, fix the state and delete what is wrong before you commit.

### Check your changes

```bash
cargo run -q -p bloodbath-core --bin bloodbath-registry -- validate registry
cargo run -q -p bloodbath-core --bin bloodbath-registry -- quotes registry [<id>...]
```

`quotes` fetches each evidence page and fails when a quote is not on it, word for word.

### Add a feature

Add a `[[feature]]` to `registry/features.toml`:

```toml
[[feature]]
id = "session-restore"
name = "Session restore"
aliases = ["restore session", "reopen last session"]
applies_to = ["development", "productivity", "terminal"]   # leave it out for all categories
description = "Reopens the windows, tabs and files you had open when you last quit."
```

- `applies_to` takes `data`, `development`, `games`, `productivity`, `server`, `social`, `system` and `terminal`.
- `description` is one plain line of at most 240 characters.
- Name a feature by what it is, not what it lacks ("Telemetry-free", not "No telemetry").
- A renamed feature keeps its old id in `renamed_from`. When the meaning changes, give it a new id.
- Each alias is a phrase people type for this feature, not an ordinary word with other meanings.
- No name, alias or id may be the name, an alias or the maker of a program in [`registry/incumbents.toml`](registry/incumbents.toml).
- An alias cannot be only a word search skips, such as "app" or "with", or contain a word about replacing, such as "alternative" or "instead".

Run `bloodbath resolve <words>` to see how a query reads.

## Manifest reference

### Optional fields

```toml
id = "example"               # when it should differ from the file name
description = "..."          # replaces the GitHub description
icon = "https://raw.githubusercontent.com/<owner>/<repo>/HEAD/logo.png"
                             # square PNG or JPEG
binaries = ["example"]       # programs to put on PATH (detected when left out)
gui = true                   # a windowed app
kind = "application"         # or "library" / "framework": searchable, never installed
unofficial = "Instagram"     # an unofficial client of this service
keywords = ["slides", "pptx"]  # up to 12 words people search for that the name
                             # and description don't contain
package = "cli/package.blood"  # the program's package.blood, if not the top one
anomaly = "bgrep"            # Anomaly's own tools only
```

For applications, `[packages]`, `[install.windows]` and a package manager under `[install]` are refused. BloodBath offers only files it read and scanned, and these could offer one nobody scanned. There is no Cargo or build-from-source option ([decision 8](docs/decisions/README.md#8-no-build-from-source)).

### Alternatives

`alternatives_to` names programs from [`registry/incumbents.toml`](registry/incumbents.toml). Add a program there if it is missing, with the command names (and for windowed programs the app menu names) that show it is installed. Give it a `maker` when the company's name isn't part of the program's.

A plain name means a full replacement. When an app replaces only part of a program, mark it `partial` and fill in `notes` and `checked`. Add `compared_on` only if you ran both programs:

```toml
alternatives_to = [
  "jq",
  { name = "curl", relation = "partial",
    notes = "Covers HTTP requests only. Keep curl for the other protocols.",
    compared_on = "linux",
    checked = "2026-12-22" },
]
```

| Field | What to write |
| --- | --- |
| `notes` | What is missing, and when people should keep the old program |
| `compared_on` | Only if you ran both programs: the system you ran them on, `windows`, `macos` or `linux` |
| `checked` | The day you last checked the comparison, as `YYYY-MM-DD` |

Without `compared_on`, the comparison reads "Compared from the documentation, checked" and the date.

Be honest. Don't claim an app is better because it is written in Blood.

An unofficial client of someone else's service must set `unofficial` to the service's name. Say in its notes what users risk, such as their account being restricted.

### Anomaly's tools

Anomaly releases its own tools on its own site, not on GitHub. `anomaly = "<tool>"` reads `https://anoma.ly/release/<tool>/cli/stable.json` instead of GitHub's latest release. It is only for repositories owned by `anomalyco`, without `package`; these may share a repository. Stars and license still come from GitHub.

### Platform overrides

When BloodBath can't match an app's release files on its own, add `[install.linux]` or `[install.macos]`.

| `type` | Means |
|---|---|
| `github-release` | Pick from the latest release; narrow it with `asset_pattern` |
| `zip`, `tar.gz`, `tar.xz`, `binary` | The same, but the file must be this format |

```toml
[install.linux]
type = "github-release"
asset_pattern = "example-*-linux-*.tar.gz"   # wildcards * and ?, any case
```

`[install.linux]` covers both Linux x86-64 and ARM64, so a pattern must match the files of both. `arches = ["x86_64"]` says what a file is when its name does not; it leaves ARM64 without a file.

An override is the only source used on that system: if the release has no matching file, the install stops instead of trying package managers.

## Work on BloodBath

```bash
cargo build --release -p bloodbath                        # app and command line
cargo build --release -p bloodbath --no-default-features  # command line only
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p <crate>                                      # while working
cargo test --workspace                                     # before you finish
```

The app needs `libxkbcommon-dev` and `libwayland-dev` on Linux.

### Rules

- **Keep it small.** A new dependency, module or abstraction needs a reason a reviewer can check.
- **Test lightly.** Keep tests that guard real behaviour.
- **No AI decides installs.** Discovery and installation follow fixed rules.
- **Adding an app never needs Rust code.** Teach the file matcher a general naming rule instead, with a test in `crates/core/src/assets.rs`.
- **Be honest in the UI.** What is unknown is shown as unknown. If BloodBath can't verify, automate or undo something, it says so.
- **Don't break the API.** The JSON in `crates/core/src/api.rs` only gains fields. Update `site/openapi.json` in the same change.
- **One address.** The website and API are at `SITE` in `crates/core/src/api.rs`, `https://hadeychaker.com/bloodbath` for now. Use it in code rather than writing it again ([moving it](docs/DEVELOPMENT.md#move-to-another-address)).
- **Commit messages** are short and plain.

More: [Development](docs/DEVELOPMENT.md) and [How BloodBath works](docs/HOW-IT-WORKS.md).

## Maintainers

A maintainer merges a pull request once its checks are clear and the source review is clean. Three labels steer the check:

| Label | What it does |
| --- | --- |
| `merge` | Accepts what the check asked a maintainer to decide. Claude reads the source, and a pull request that only adds apps merges once CI passes, if no check failed and nothing looked suspicious. Otherwise the check says why and removes the label |
| `hold` | Claude does not read the source. Drafts are not read either |
| `recheck` | Runs the check again |

Before merging a registry pull request by hand:

```bash
cargo build -p bloodbath-core --bin bloodbath-registry
bash .github/app-check/fits-main.sh <number> target/debug/bloodbath-registry
```

The source review needs the `ANTHROPIC_API_KEY` secret and VirusTotal needs `VIRUSTOTAL_API_KEY`. Without them those checks have not run, and must not be read as passed.

[`registry/security.toml`](registry/security.toml) pulls releases and accepts upstream changes. Once the Registry workflow is publishing, a merge publishes a new index.

```toml
[[block]]                    # never offer this
app = "example"
versions = ["v1.4.0"]        # leave out versions and sha256 to pull the whole app
sha256 = ["<64 hex digits>"] # optional: one exact file, if it was swapped
reason = "v1.4.0 was uploaded from a compromised account."   # shown to people who have it
date = "2026-12-22"

[[accept]]                   # a change you have checked, from the alert issue
app = "example"
repo_id = 123456789          # and/or owner_id, version, or sha256 = ["<new file's hash>"]
```

When an app's repository is re-created or changes owner, a release file is replaced, or a new project's release was made less verifiably than the one before, the registry keeps offering the previous release and opens a `Registry alert: <id>` issue. Check what changed, add an `[[accept]]` or a `[[block]]`, and close the issue.
