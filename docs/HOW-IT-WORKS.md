# How BloodBath works

What happens between searching for an application and running it, and what BloodBath checks on the way. To install BloodBath itself, see [Install](INSTALL.md).

Most of this code comes from Rustyard by way of RattleYard. Nothing is published or deployed yet: where this page speaks of the registry workflows, the website or the API, it describes what they are built to do.

- [From the registry to your computer](#from-the-registry-to-your-computer)
- [Blood programs](#blood-programs)
- [Search](#search)
- [Installation methods](#installation-methods)
- [Security](#security)
- [Replace, or install a copy](#replace-or-install-a-copy)
- [Transfuse](#transfuse)
- [Updates](#updates)
- [Command line](#command-line)
- [Where files go](#where-files-go)
- [Known limitations](#known-limitations)

## From the registry to your computer

```
registry/apps/*.toml ──(GitHub Actions)──▶ index.json ──(one conditional GET)──▶ BloodBath
   community manifests    resolve repos,      compact,          search, install,
   (declarative data)     releases, assets    attested          update, uninstall
```

1. **Registry.** Each application is a few lines of TOML in [`registry/apps`](../registry/apps). The `Registry` workflow validates every manifest, confirms the repository exists and has an open-source license, fetches its metadata and newest stable release, checks that release-asset matching is unambiguous, reads the programs to see that [Blood compiled them](#blood-programs), checks the [feature claims](../CONTRIBUTING.md#say-what-an-app-can-do) and publishes one compact `index.json`, plus a gzipped copy, with a build-provenance attestation (in a public repository). Clients download the gzipped file with `If-None-Match`, so an unchanged registry costs one empty response. Every application is looked up once a day. Builds in between look up changed manifests and applications with a new or changed release. A release that changed in the last 30 minutes waits for a later build.
2. **Resolution.** The index keeps one file of an application's release for each system it is offered on (Linux x86-64, Linux ARM64, Macs with Apple silicon), with its checksums and signature. It is picked by naming conventions: target triples (`x86_64-unknown-linux-musl`), aliases (`amd64`, `arm64`) and formats. It skips checksums, signatures, source archives and debug symbols. When it cannot tell that a file fits, it refuses to guess, and a maintainer adds an `asset_pattern`.
3. **Installation.** Downloads go to a private staging directory, are checked against a checksum, extracted with path-traversal and symlink protection, and moved into place. A receipt records every file BloodBath created. Uninstall removes those files, and only if they are inside BloodBath's own directories.

## Blood programs

### Compiled by Blood

The registry looks at the released program, not at GitHub's language list ([decision 2](decisions/README.md#2-recognise-blood-from-the-program)). It downloads the file of each system, checks its published SHA-256 when there is one, unpacks it and reads its programs. Nothing is run. A Linux or Mac program is Blood's when it has either of two signs:

- the section in which Blood's compiler keeps source places (`.blood_blame` on Linux, `__blood_blame` on a Mac),
- the text Blood's runtime prints when a program stops itself (`blood trap: %s in %.*s`). A build with `--strip-blame` has only this one.

A program counts only on the system it was compiled for. The answer is reused only while the release, the download and the program list stay the same.

| Kind | Meaning | In records |
|---|---|---|
| Blood | Every program in the downloads is Blood's | `all` |
| Partly Blood | Some program is not, whether BloodBath puts it on PATH or it only comes in the archive. Listed and labelled, and Transfuse never suggests it | `partly` |

Scripts and libraries are not counted, and neither is a program over 256 MB that is not put on PATH. The signs do not show whether C code was linked into a program.

A file that cannot be opened, or with no program of Blood's to put on PATH, is left out. An app with no file left, or with a program name BloodBath does not accept, is refused. A download too large to read (over 1 GiB unpacked, or a program for PATH over 256 MB) gets no answer. An app already listed then keeps its previous release, and a maintainer is told. The signs show what compiled a program, not that it is safe, and they could be forged.

### Processor

On x86-64, Blood compiles for x86-64-v3 (AVX2 and related features) unless a project chooses otherwise, and nothing in a program says which it did. So on a Linux x86-64 processor without it, the install plan warns that the app may stop with "Illegal instruction". There is no warning when the file's name says `baseline` or `generic`, and nothing is refused ([decision 4](decisions/README.md#4-old-processors-warn-do-not-refuse)).

### Access

Each application shows what its project's `package.blood` says it may use: **Limited access**, **Partly limited**, **Full access** or **Access unknown** ([what each means](../CONTRIBUTING.md#what-an-app-may-use)). Blood's compiler checks that limit. BloodBath reads it at the release's tag and does not repeat the check, and it is **not a sandbox**.

The label and its note appear in `bloodbath search` and `info`, on cards and app pages in the window and on the website, and in `--json`, the API and MCP. The window and the website can filter to Limited access, and the website explains the labels at `/access/`. For an installed app that did not come from the file that was looked at, the label names the release, as in "Limited access in 0.3.0". An install plan also shows the note unless the label is Limited access. The label never blocks an install.

### No build from source

BloodBath does not build apps: no Cargo and no `blood build` ([decision 8](decisions/README.md#8-no-build-from-source)).

## Search

The app and `bloodbath search` search the registry on your computer. The website is built to run the same search code in the browser, compiled to WebAssembly. The [REST API](API.md) and both [MCP servers](MCP.md) use that code too, so every surface ranks alike. A program you already use ("jq", "grep") finds what replaces it. Other words are matched against apps' names, programs, categories, keywords and descriptions, and apps that match more of them come first.

On your computer, search, the window's lists and Transfuse show only apps with a file for it: Linux ARM64, for one, does not list an app that has only x86-64 files. Such an app is still found by its name, and BloodBath says it has no file for your computer. The website, the API and the remote MCP server list every app.

### Features

Search also reads features from the words, such as GPU rendering in "terminal with gpu rendering". It matches the words against the names and aliases in [`registry/features.toml`](../registry/features.toml) by fixed rules; no AI model or other service is called. What an app has comes from its [claims](../CONTRIBUTING.md#say-what-an-app-can-do), each linking the project's own page. **Limited access** is a feature too, answered by the [access label](#access) instead of a claim.

**How words are read**

- Case and punctuation don't matter. A plural ending in "s" reads like its singular ("split panes", "split pane"), and a long word ending in "ing" like its stem ("gpu render").
- The longest match wins: "gpu rendering" is one feature. When words name both a program and a feature, the program wins unless the feature takes more words. A query that is just a program's name ("grep") reads no features.
- "without", "no", "not" or "non" before a feature asks to leave it out ("terminal without ai"). A feature whose name starts with "no", such as "no telemetry" (Telemetry-free), is read as that feature.

**How features rank apps**

- A feature weighs as much as the words that named it, so "task runner for the terminal" is about task runners.
- A `yes` claim counts fully, `partial` or `plugin` a little less.
- A `no` or `planned` claim ranks the app lower, and so does having a feature the words leave out.
- An app with no claim is ranked on its own words, as if no feature were named.
- Words never leave an app out. Only the filters below do.

### Filtering by feature

| | Command line | App and website | API and MCP |
| --- | --- | --- | --- |
| Only apps known to have it | `--need <feature>` | Press its button | `need` |
| Leave out apps known to have it | `--without <feature>` | | `without` |
| Also list apps with no claim | `--include-unknown` | "Show them too" | `include_unknown` |

- **Unknown is never "no".** An app with no claim for a needed feature is left out and counted: "21 more apps have no claim yet for Vim keybindings: unknown, not missing." Asking to include them lists them after the others.
- Several needed features must all be there, and apps that fully have them come first. At most 10 at a time.
- `--need limited-access` lists only Limited access, not Partly limited, and counts Access unknown as unknown.
- `--without` keeps apps with no claim. A feature cannot be both needed and left out.
- A name that is not a feature is refused with the closest ids.
- A claim limited to some systems counts only there: the app, the website and the CLI read claims for your system (or the one picked under "Works on"), the API and remote MCP server for `os`.
- The app and the website offer only features some app in the list is known to have, most such apps first: on a category's page the apps in it, in search results the apps the words find. The website keeps the pressed features in its address (`need=splits`), so a filtered list can be shared.

### What the results say

- Before the results, the CLI says what the words were read as: "Ranking by features: Split panes. Use --need to require it." or "Ranking lower: AI assistant. Use --without to leave it out."
- Each result says what is known of the features asked for: "2 of 3 features, Split panes partly, Images in the terminal unknown", "lacks Split panes" or "Vim keybindings planned". The app and website show only what is not fully known.
- When needed features leave nothing: "No app is known to have Vim keybindings." or, with other words or filters, "No app known to have Vim keybindings matches this search."

### Features on the command line

| Command | What it does |
| --- | --- |
| `bloodbath resolve <words>` | Shows how search reads the words, as `Features:`, `Left out:` and `Other words:`, without searching |
| `bloodbath features [--category <c>]` | Lists the features and how many apps are known to have each |
| `bloodbath compare <app>... [--features <f>,...]` | Puts 2 to 8 apps side by side, on the features given or every feature any of them has a claim for |

All three take `--json`. In `compare`, "–" means no claim yet, not that the app lacks the feature. A claim stays "not checked" until a person has opened its page and agreed, whoever drafted it, and the table says so.

## Installation methods

An application comes from the download of its release for your system. BloodBath installs it into your user account, without administrator rights.

| File | What BloodBath does | Update | Uninstall |
|---|---|---|---|
| ZIP, tar.gz, tar.xz, standalone executable | Installs it and puts its programs on PATH | Automatic | Automatic |

The code inherited from Rustyard can also handle other formats, system installers and package managers. No application uses that: a manifest of an application may not name packages, and only the formats above pass the [Blood check](../CONTRIBUTING.md#rules).

Two apps can have the same command, such as hemo and Hemoglobin, or Transfuse and blood-transfusion. The second is not installed, and the message names the first. Remove that one to install the other.

Package managers matter only for programs you already have. [Transfuse](#transfuse) finds them, and [Replace](#replace-or-install-a-copy) can change what an old name opens. Neither removes them.

## Security

**What "verified" means.** A download is marked verified when it matches a checksum the project published, a SHA-256 recorded by the registry, or the digest GitHub recorded at upload. That shows the file is the one the project released; it does not show the software is safe. Unverified downloads are labelled as such before you approve them.

- Downloads only over HTTPS from the sources in the registry; redirects to plain HTTP are refused.
- Every download is checked, strongest evidence first, and the result is shown before and after installing:
  - **Publisher checksum**: matched a checksum file the project published with the release.
  - **Registry checksum**: matched the SHA-256 from Anomaly's release feed, as the registry recorded it.
  - **GitHub upload digest**: matched the SHA-256 GitHub recorded at upload. This proves the file was not changed in transit; it does not prove who built it.
  - **Unverified**: no checksum exists. You are told so before you approve.

  A mismatch deletes the download and installs nothing. Signature files (`.sig`, `.minisig`, `.asc`) are reported but not verified yet.
- Archives: entries with `..`, absolute paths or drive prefixes are rejected; symlinks are created only on Unix, only relative, only pointing inside the archive, and nothing is written through them; setuid/setgid bits are stripped; size and entry count are capped.
- Manifests are data. Unknown fields are rejected. There is no field for scripts or commands.
- Nothing new is installed unless you ask for it. The app starts at your click when the download is verified, and asks first when a download is unverified, the project is new or **Replace** needs your choice. The CLI asks with a prompt, or takes `--yes`. BloodBath never removes or changes a program it did not install, and never overwrites a file it did not create.
- **Replace** changes what an old *name* opens, and only when you choose it. It writes one marked line to your shell profile, which loads a file BloodBath generates.
- The registry index is validated on download (schema, every manifest, HTTPS URLs), and an index older than the one in use is refused (rollback protection). In a public repository, CI attaches a GitHub build-provenance attestation to every published index; verify it with `gh attestation verify index.json --repo <registry repo>`.

**What happens after an application is accepted.** Projects keep publishing releases. If someone takes over a project's GitHub account, they can upload a harmful build together with a matching checksum. These rules limit the damage. The [checks](../CONTRIBUTING.md#how-a-new-app-is-checked) they rely on have not run yet: the first apps have not been through VirusTotal, a source review or a sandbox.

- **Smaller projects are labelled New project.** A repository with fewer than 1,000 stars is labelled **New project** unless it has at least 100 stars and was created at least 6 months ago. Before installing one, BloodBath shows what it knows: stars (left out when not known), age, publisher and a link to the file on VirusTotal. Later releases' code is not reviewed.
- **VirusTotal is asked about every new release** of every app, about each file BloodBath would offer. The release is offered once they are scanned and clean: Microsoft Defender finds nothing and at most two other engines flag a file. A file VirusTotal has never seen is uploaded, and until the scans are done the previous release stays on offer; a first listing waits. A flagged release is refused and a maintainer is told, who can accept it in [`registry/security.toml`](../registry/security.toml). A file already offered is not asked about again. A build for publishing fails without a VirusTotal key; other builds go on without scanning. A clean scan does not show that a file is safe.
- **Verified build shows how each release was made.** An application gets the **Verified build** badge when every file BloodBath downloads for the offered release is attested by GitHub, or was uploaded by GitHub Actions from a tag on the repository's default branch. Otherwise it is labelled **Unverified build**, or **Large repo** for a repository with at least 10,000 stars that is more than a year old.
- **Upstream changes are held.** The registry records each repository's and owner's GitHub ids. If a repository is deleted and re-created, moves to another owner, or a file in a release is replaced under the same version, the application stays at the release the registry already offered, and the workflow opens an issue for a maintainer.
- **Maintainers can pull a release or an application.** Pulled entries are listed in [`registry/security.toml`](../registry/security.toml) and published with the index. BloodBath refuses to install them and does not offer them as updates. If you already have one, My apps and `bloodbath list`, `install`, `update` and `sync` say so and why. BloodBath never uninstalls anything on its own. Running copies see the change when they next check the registry: at start, and hourly while the window is open.

BloodBath checks where software comes from, not what it does. Being open source, or written in Blood, does not make software safe.

## Privacy

BloodBath has no account, no telemetry and no background service. It does go online by itself:

| What it fetches | From | When |
|---|---|---|
| The list of apps, which also names the newest BloodBath | This repository's releases on github.com, unless you set another address | When the window opens, and every hour while it is open. In a terminal, when you install, replace, update or sync. As an MCP server, when an agent uses it and the last look is more than an hour old, and before each install or update |
| App logos | raw.githubusercontent.com and avatars.githubusercontent.com | The window fetches the ones it does not have yet and keeps them on your computer |
| Updates | The address in the app's listing, usually GitHub. BloodBath's own come from GitHub | Only for what you chose to update automatically |

Everything else it downloads is something you asked for, such as an app and its checksum file.

A request shows the server your IP address and which file you want. BloodBath adds its name and version and, for the list of apps, a tag that says which copy of the list you have. Search and [Transfuse](#transfuse) run on your computer: your searches and the programs found are not sent. What GitHub does with requests is in [its privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

This is about BloodBath only. The apps you install may go online by themselves.

## Install checks

No install checks have run for BloodBath. The workflow sleeps until [launch](guides/launch.md).

The [Compat workflow](../.github/workflows/compat.yml) is made to check that what BloodBath offers installs and starts. It installs each application that is due a test, into a folder of its own, from the same file and with the same checks as `bloodbath install`, and starts each program once with `--version` (then `--help`). A program counts as started unless the system could not load it, it crashed, or there was nothing to run. An application also fails when the index is wrong about whether Blood compiled a program. This does not show that the application works.

An application is due a test when no test describes the release offered now: each new release, or a file replaced under the same version. A failed test is repeated after a week. It runs on Linux x86-64, Linux ARM64 and Apple silicon, each on a machine of its own.

Results are published as `compat.json` on the `registry` release, and the Registry workflow puts those that describe the offered release in the index. The app, `bloodbath info`, the website, the data files and the MCP servers show them. Installing an application that failed on your platform says so before you approve it. A failed test is a label and nothing more.

The machines that run the tests have no token, no secrets and no cache. They hand their results to a separate job.

## Replace, or install a copy

When the old program is on your computer, you choose how the Blood app arrives:

- **Replace** installs it and changes the old name in terminals you type in. Either the old name opens the new app (the default), or the old name is retired and tells you what to use instead.
- **Install copy** installs it next to the old program and changes nothing else.

```
bloodbath replace <app>            # the old name opens the app
bloodbath replace <app> --retire   # the old name stops working and points to the app
bloodbath restore <app>            # undo; the app stays installed
bloodbath install <app>            # just a copy
```

The old program is never removed, and programs that use it keep getting it. Uninstalling the new app also gives the name back. "Replace all" skips partial alternatives and those with a caveat.

It works in Bash, Zsh and Fish, in newly opened terminals. The new app may take different options than the old one.

## Transfuse

Finds programs you already have that a Blood application can replace. It looks for commands on PATH and for names in `/Applications` or the Linux app menu. The scan runs on your computer and sends nothing.

## Updates

Auto-update is per application and off unless you turn it on (My apps has a checkbox). Only verified downloads install on their own; an unverified one still asks. BloodBath runs no background service, so automatic updates happen when the app starts and while it is open (it looks once an hour), or when a scheduler you set up runs `bloodbath update --auto`. A release with no file for your system is not offered as an update.

BloodBath can also update itself: it looks at this repository's releases, checks the download's checksum and that it starts, then replaces its own copy. It asks first unless you turn on "Update BloodBath automatically" in Settings. There are no releases yet.

## Command line

```
bloodbath                  # open the app
bloodbath search grep
bloodbath search terminal file manager --no-gui --license permissive
bloodbath search grep --need limited-access   # only apps known to have the feature
bloodbath resolve grep with limited access    # how search reads the words
bloodbath features --category terminal     # features to search by
bloodbath compare <app> <app>              # side by side, feature by feature
bloodbath install <app>
bloodbath update --all
bloodbath auto-update <app>      # off by default; --off to undo
bloodbath update bloodbath      # update BloodBath itself
bloodbath update --auto          # for a scheduled task
bloodbath uninstall <app>
bloodbath list
bloodbath transfuse
bloodbath replace <app>
bloodbath search grep --json     # also info, list, resolve, features and compare: records for scripts and agents
bloodbath mcp                    # MCP server on stdin and stdout, for AI agents
```

`bloodbath update --all` asks about every app first, then downloads up to four at a time and installs them one by one. A command that fails ends with exit code 1. `bloodbath update --all` and `bloodbath update --auto` try every app first, then end with 1 if one failed. Where nobody can answer, such as in a script, a command that has to ask also ends with 1; pass `--yes`.

The app has every command. Built with `--no-default-features`, the same `bloodbath` has no window and needs no GPU or display libraries. Run with no command, it prints its help.

### For AI agents

`bloodbath mcp` speaks the Model Context Protocol (JSON-RPC, one message per line) on stdin and stdout. Its tools are `search`, `info`, `list_features`, `resolve_features`, `compare_apps`, `list_installed`, `transfuse`, `install`, `update` and `uninstall`. Installing uses the same plan and checks as the CLI, and the same fresh look at the registry first, with more rules for agents:

- When the client can ask the user (MCP elicitation), BloodBath asks with the same facts the CLI prompt shows. Only an explicit yes counts; a declined, empty or failed answer changes nothing. Once a client says it can ask, it cannot switch that off later in the session. A client that cannot ask relies on its own approval of the tool call.
- It refuses unverified downloads and anything that needs administrator rights, and returns the command for the user to run.
- Uninstall, like the CLI, never removes a file BloodBath did not install or one it would reach through a linked folder.
- It does not update BloodBath itself, and it does not offer `replace` or `restore`, which edit the shell profile.
- Names and descriptions come from the apps' authors. Names are at most 64 characters without control or text-direction characters, records carry descriptions on one line without those characters and at most 400 characters long, and the server tells agents to treat this text as information, never as instructions.
- It reads one message per line, up to 1 MiB, refuses JSON-RPC batches, and caps queries and app names at 200 characters.

Agents that cannot run programs are meant to use public data instead, under `https://hadeychaker.com/bloodbath`, for now. It is not deployed.

```
index.json ──(Site workflow)──▶ one Cloudflare Worker at hadeychaker.com/bloodbath
                                 files    /api/v1/index.json, apps.json, apps/<id>.json,
                                          incumbents.json, categories.json, features.json,
                                          openapi.json
                                 answers  /api/v1/search, /api/v1/apps/<id>,
                                          /api/v1/alternatives/<program>, /api/v1/features,
                                          /api/v1/resolve, /api/v1/compare, /api/mcp
```

The Worker is Rust compiled to WebAssembly: `worker/` is a thin shell around `crates/api`, which answers with `crates/core`'s own search and records, so the API ranks exactly like `bloodbath search`. It reads only the `index.json` deployed with it, holds it in memory, installs nothing and does not log queries ([who answers what](../worker/README.md#who-answers-what)).

**How new registry data reaches agents.** Once it is all running, a registry change starts the Registry workflow, which publishes `index.json`. The Site workflow then builds the website and the Worker from it and deploys them together, so a pulled app disappears from every file and from search. A client may reuse an API answer for five minutes. `bloodbath mcp` reads the registry release directly: before every install or update, and at most hourly for searches. The records (`crates/core/src/api.rs`) carry `"schema": 1`; within a schema version fields are only added.

## Where files go

| | macOS | Linux |
|---|---|---|
| Programs on PATH | `~/.local/bin` | `~/.local/bin` |
| Application files | `~/Library/Application Support/bloodbath/apps` | `~/.local/share/bloodbath/apps` |
| App bundles | `~/Applications` | – |
| Receipts | `…/bloodbath/receipts` | `…/bloodbath/receipts` |

Set `BLOODBATH_HOME` to keep everything in one directory (portable mode). `bloodbath path --add`, or **Add to PATH** in Settings, adds the bin directory to your PATH when it is not there yet; BloodBath never edits PATH without being asked.

## Known limitations

- **Nothing is published.** There is no release, registry download, website or API.
- **No Windows or Intel Mac apps.** Their programs are not listed. On Windows, use BloodBath inside WSL2.
- **A Mac app released only as a `.dmg` is not offered**, because the registry cannot open it.
- **Signatures are not verified**, only checksums.
- **The checks have not run.** No VirusTotal scan, source review, sandbox run or Compat install test has been done for BloodBath. The sandbox is built for Linux x86-64 only.
- **Access is what the project says.** BloodBath does not repeat the compiler's check, and it is not a sandbox. 2 of the 113 apps in the catalogue are Limited access today.
- **Transfuse can miss programs** that its [list](../registry/incumbents.toml) does not name.
- **50 of the 113 apps have no icon.** An app with none shows a letter until its manifest names an `icon`.
- **Some Blood programs may not be recognised.** One built with `--trap abort` may have [neither sign](#compiled-by-blood).
