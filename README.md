# BloodBath

BloodBath is an app store and package manager for programs written in [Blood](https://github.com/anomalyco/blood), the systems language by Anomaly. You search by the program you already use, see what can replace it, and install, update or remove it, in a window or on the command line.

![BloodBath: software written in Blood, ready to run.](docs/assets/hero.png)

**Unofficial: not affiliated with Anomaly or Rustyard's makers.**

## Status

**Not launched.**

- There is no release, no website and no published index. The website and its API will be at `https://hadeychaker.com/bloodbath`, for now.
- The index in this repository, which a build from source carries, is **unscanned**: no app in it has been through VirusTotal, a source review or a sandbox.
- CI tests the code on Linux x86-64, Linux ARM64 and a Mac. Nothing that publishes or deploys has run, and no release has been built.
- Blood itself is early pre-alpha.

The [plan](docs/plan/README.md) says what is left before a launch.

## What you can do with it

| | |
|---|---|
| Find a replacement | Search by the program you use, such as `jq` or `grep` |
| Install, update, uninstall | Into your user account. Uninstalling removes only what BloodBath put there |
| Take over a command | `replace` makes the old name open the new app, and `restore` undoes it. The old program stays |
| Transfuse | Lists the programs on your computer that have a Blood alternative |
| Use a window | The same store as a desktop app |
| Serve others | A website, a REST API and MCP servers (written, not deployed) |

## Try it

Building from source is the only way today. You need Rust 1.89 or later and git. On Windows, use WSL2. The code is not on `main` until the [first merge](docs/guides/launch.md#1-put-the-code-on-main); until then, clone the branch with `-b claude/zealous-goodall-dd6m8k`.

```bash
sudo apt install libxkbcommon-dev libwayland-dev   # Linux only: for the window
git clone https://github.com/Bigchaka02/Blood-Bath
cd Blood-Bath
cargo build --locked -p bloodbath
```

A temporary `HOME` keeps your own files out of it:

```console
$ HOME=$(mktemp -d) target/debug/bloodbath search jq
bjq            Runs jq filters over JSON files, with jq's options and…   35516★  drop-in for jq, access unknown
uq             Queries, edits and converts YAML, JSON, XML, TOML and …      19★  similar for jq, full access

$ HOME=$(mktemp -d) target/debug/bloodbath info bloodtop
bloodtop (Application)
  …
  Built with: Blood only
  Full access: The project sets no limit, so the app may use everything your account can. That is common, and not a sign of anything bad.
  …
  Install:    Download bloodtop-v0.5.1-linux-x86_64.tar.gz (0.5 MB) from github.com and install it for your user account. (Verified: publisher checksum)

$ HOME=$(mktemp -d) target/debug/bloodbath transfuse
…
grep (/usr/bin/grep)
  → bgrep        Similar                available
      Takes ripgrep's flags, not grep's.
…
jq (/usr/bin/jq)
  → bjq          Drop-in                available
  → uq           Similar                available
      Some parts of jq's language are missing.
…

$ HOME=$(mktemp -d) target/debug/bloodbath list
Nothing installed yet. Try `bloodbath search jq`.
```

bjq is one of Anomaly's own tools, so its stars are those of the whole Blood repository. `target/debug/bloodbath --help` lists every command. More in [Install](docs/INSTALL.md).

## What it checks before offering a file

The registry is built to do this when it publishes the index. It has not yet, as [Status](#status) says.

- It reads the release file and looks for [what Blood leaves in a program](docs/HOW-IT-WORKS.md#compiled-by-blood), for the system the file is offered on. Nothing is run.
- VirusTotal scans the file. A flagged release is not offered unless a maintainer accepts that exact file.
- A repository that is re-created or changes owner, or a file replaced in a release, keeps the previous release on offer until a maintainer has looked.
- BloodBath checks the download against a checksum before installing it, and tells you when there is none.

A new submission is also meant to get a [source review and a sandbox run](CONTRIBUTING.md#how-a-new-app-is-checked). None of this shows that a program is safe. See [security](docs/HOW-IT-WORKS.md#security).

## Access labels

A Blood project can limit what its app may use, such as files or the network, and Blood's compiler checks that limit. BloodBath shows what the project's source declares. It has not repeated the check, and it is not a sandbox.

| Label | Meaning | Apps today |
|---|---|---|
| Limited access | Only what the label's note lists | 2 |
| Partly limited | There is a limit, but something in the app can go past it | 30 |
| Full access | The project sets no limit, which is common | 66 |
| Access unknown | BloodBath could not read it | 15 |

The 15 unknown are Anomaly's own tools: their release feed does not say which source a file was built from.

[What each label requires](CONTRIBUTING.md#what-an-app-may-use).

## What is in the catalogue

113 apps: 83 for Linux and Macs, 24 for Linux only and 6 for Macs only. Linux x86-64 has 107 of them, Linux ARM64 65 and Macs with Apple silicon 89. Five are labelled **Partly Blood**, and 50 have no icon. An app released for Macs only as a `.dmg` is not offered. Transfuse and search know 443 programs by name, from [`registry/incumbents.toml`](registry/incumbents.toml).

To add one, see [Add an app](CONTRIBUTING.md#add-an-app). A manifest is data only.

## Documentation and credits

[docs/README.md](docs/README.md) lists every page. To report a vulnerability, see [SECURITY.md](.github/SECURITY.md).

BloodBath by [Bigchaka02](https://github.com/Bigchaka02), based on [RattleYard](https://github.com/Bigchaka02/RattleYard) by the same author and on [Rustyard](https://github.com/rustyardorg/rustyard) by Einar Holt, Mikkel Skretteberg, Oscar Westbye and contributors. MIT licensed: see [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).
