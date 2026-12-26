# BloodBath

Software written in Blood, ready to run.

BloodBath is an app store and package manager for programs made with [Blood](https://github.com/anomalyco/blood), Anomaly's systems language. You search by the program you already use, see what can replace it, and install, update or remove it.

**Early. Not launched. Unofficial.** BloodBath is not affiliated with or endorsed by Anomaly or by Rustyard's makers.

## State

As of 24 December 2026:

- Nothing is released, published or deployed. There are no downloads and no website.
- The code is [Rustyard](https://github.com/rustyardorg/rustyard) v0.49.1, renamed, with Blood's rules added: recognising Blood programs, refusing processors that cannot run them, and proof labels.
- A first catalogue of [13 apps](#the-first-13-apps) is built into the program. You can install them from a source build.

The [plan](docs/plan/README.md) has the steps and what is left.

## The first 13 apps

| App | What it is | Replaces | Proof label |
|---|---|---|---|
| bob | 3D models from scripts | Blender (in part), OpenSCAD (in part) | No proofs |
| gz | Compresses and unpacks `.gz` files | gzip (in part), pigz (in part) | Proofs checked |
| lastcopy | Finds identical files and moves copies to quarantine | fdupes (in part), dupeGuru (in part) | Proofs checked |
| Mojian | Markdown viewer and printer, with a window | Typora (in part) | Partly proved |
| plotlet | Turns a table of text into a PNG or SVG chart | Matplotlib (in part), gnuplot (in part) | Proofs checked |
| rablog | Static blog from Markdown | Hugo (in part), Jekyll (in part) | No proofs |
| ratshade | Renders 3D model files to pictures | MeshLab (in part) | Proofs checked |
| blood-mermaid | Mermaid diagrams to SVG and PNG | Mermaid CLI (in part) | No proofs |
| plot (`blood-plot`) | Charts from text | Matplotlib (in part) | Proofs unknown |
| bloodtape | Animated terminal pictures | VHS (in part) | Proofs unknown |
| rjq | JSON filter that runs jq programs | jq | Proofs checked |
| spex | Cleans up pixel art and makes sprite sheets | Aseprite (in part) | Proofs checked |
| strictpatch | Exact search-and-replace edits | patch (in part) | Proofs checked |

7 are labelled Proofs checked, 1 Partly proved, 3 No proofs and 2 Proofs unknown. A label is the project's own claim about one release, not a test by us. All are native Blood programs except Mojian, which is mixed. All are labelled **New project**.

Every file was matched to its release and SHA-256. The installs were tested end to end on one Linux machine. **We never started or vetted any of the programs.**

## Example session

Trimmed, and written from the command line's code rather than recorded. `…` marks lines or values left out.

```text
$ bloodbath search jq
rjq            Filters and reshapes JSON on the command line, running…           drop-in for jq, proofs checked

$ bloodbath transfuse
jq (/usr/bin/jq)
  → rjq          Drop-in                available
…

$ bloodbath install rjq
rjq 0.3.0
  Download rjq-v0.3.0-x86_64-unknown-linux-blood.tar.gz (1.2 MB) from github.com and install it for your user account.
  Verified: publisher checksum
  New project: on GitHub since December 2026. Few people use it yet, so a bad release may go unnoticed for a while.
  …
Install rjq? [y/N] y
  …
rjq 0.3.0 installed.
  Verified: publisher checksum
  Run it with: rjq

$ bloodbath replace rjq
  The old program stays installed. Undo with `bloodbath restore rjq`.
Make jq open rjq in your terminals? [y/N] y
In new terminals, `jq` now opens rjq.

$ bloodbath restore rjq
In new terminals, `jq` opens the original again. rjq is still installed.

$ bloodbath uninstall rjq
Uninstall rjq 0.3.0? [y/N] y
rjq uninstalled (… items removed).
```

Until the catalogue is published online, BloodBath may also say that it could not refresh it and is using the built-in one.

## Install

The only way today is to build from source on Linux (on Windows, in WSL2). You need Rust 1.89 or later and git.

```bash
git clone --branch develop https://github.com/Bigchaka02/Blood-Bath
cd Blood-Bath

# The desktop app and the command line (needs libxkbcommon-dev and libwayland-dev)
cargo build --release --locked -p bloodbath

# Or the command line only
cargo build --release --locked -p bloodbath --no-default-features
```

The `develop` branch is not on GitHub yet, and the repository is private. [Install](docs/INSTALL.md) says what works before and after the first merge.

The program is `target/release/bloodbath`. Run `target/release/bloodbath --help` for the commands. No catalogue is published online yet; the program uses the one built into it. More in [Install](docs/INSTALL.md).

The first release will be for Linux x86-64. On Windows that means WSL2. macOS may come later, if at all.

## What it is built to do

| Job | How |
|---|---|
| Find a replacement | Search by the name of a program you use, such as `grep` |
| Install, update, remove | From the desktop app or the command line |
| Take over an old command name | `bloodbath replace`, undone with `bloodbath restore` |
| Scan this computer | `bloodbath transfuse` lists programs that have a Blood alternative |
| Serve scripts and agents | A website, a REST API and MCP servers (none deployed yet) |

## What it lists

An app is listed when:

- it has a public GitHub repository with an open-source license,
- a release has a Linux x86-64 download,
- the programs it installs were compiled by Blood. If only some were, it is labelled **Partly Blood**.

Its manifest is data only, with no commands or scripts. See [Add an app](CONTRIBUTING.md#add-an-app).

## What you should know about safety

- Blood is a research preview. It is not maintained and not security audited.
- Blood programs need an x86-64-v3 processor (AVX2). Nothing in a program checks this when it starts.
- A build with proofs skipped gives no guarantees: even safe code can corrupt memory. A proved build rules out undefined behaviour under listed assumptions. It does not rule out bugs.
- Each app is labelled **Proofs checked**, **Partly proved**, **No proofs** or **Proofs unknown**. It is about the Linux x86-64 file only, and is the project's own claim about one release, with a link. BloodBath does not repeat the proofs. See [what the labels mean](docs/FAQ.md#what-do-the-proof-labels-mean).
- A matching checksum shows you got the file the project released, not that it is safe.
- BloodBath has no account and no telemetry. See [what it sends over the network](docs/HOW-IT-WORKS.md#privacy).
- The first apps have not been through VirusTotal, a source review or a sandbox, and we never started them. Those checks are to run before anything is public.

## Documentation

[docs/README.md](docs/README.md) lists every page. To add an app or work on the code, see [CONTRIBUTING.md](CONTRIBUTING.md). To report a vulnerability, see [SECURITY.md](.github/SECURITY.md).

## Credits

BloodBath by [Bigchaka02](https://github.com/Bigchaka02), based on [Rustyard](https://github.com/rustyardorg/rustyard) by Einar Holt, Mikkel Skretteberg, Oscar Westbye and contributors. MIT licensed: see [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).
