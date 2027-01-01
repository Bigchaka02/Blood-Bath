# Decisions

| # | Decision |
|---|---|
| 1 | [Fork RattleYard by script](#1-fork-rattleyard-by-script) |
| 2 | [Recognise Blood from the program](#2-recognise-blood-from-the-program) |
| 3 | [Three platforms, one file each](#3-three-platforms-one-file-each) |
| 4 | [Old processors: warn, do not refuse](#4-old-processors-warn-do-not-refuse) |
| 5 | [An access label read from the project](#5-an-access-label-read-from-the-project) |
| 6 | [Anomaly's tools come from Anomaly's release feed](#6-anomalys-tools-come-from-anomalys-release-feed) |
| 7 | [Asleep until launch](#7-asleep-until-launch) |
| 8 | [No build from source](#8-no-build-from-source) |
| 9 | [Full facts in the first index](#9-full-facts-in-the-first-index) |
| 10 | [One Worker for the website and the API](#10-one-worker-for-the-website-and-the-api) |

## 1. Fork RattleYard by script

**Chosen.** A script, `tools/upstream/rebrand.py`, turned a RattleYard checkout into the tree BloodBath started from, with tables of names and colours. It was removed after that use, and git keeps it. What is left in the file is `--check`, which fails when an old name is left where it does not belong; CI runs it.

**Why.** RattleYard already does this job for Rattle, and RattleYard is itself a fork of Rustyard.

**Rejected.** A generated `upstream` branch to merge from, as RattleYard has.

## 2. Recognise Blood from the program

**Chosen.** Read the released file. A Linux (ELF) or Mac (Mach-O) program is Blood's when it has the section for source places that Blood's compiler adds (`.blood_blame`, `__TEXT,__blood_blame`) or the text its runtime prints when a program stops itself (`blood trap: %s in %.*s`). `strip` keeps both; a build with `--strip-blame` has only the text, and one with `--trap abort` may have neither. Of 518 programs looked at, 454 had both, 4 only the text and 60 neither. An app is all Blood or **Partly Blood**, counting every program in its downloads.

**Why.** GitHub does not know the language.

**Rejected.** GitHub's language list. RattleYard's native and mixed: C code linked into a program cannot be told from the file. Windows programs and WebAssembly are not looked at.

## 3. Three platforms, one file each

**Chosen.** Linux x86-64, Linux ARM64 and Macs with Apple silicon. The index keeps one file of an app's release for each, and every one is downloaded, read and scanned before it is offered. A program counts only on the system Blood compiled it for. A file with no Blood program is left out, and an app with no file left is refused. When a file cannot be looked at, or VirusTotal is not done with it, the app keeps its previous release.

**Why.** Blood officially supports these three, many apps ship all three, and some only macOS.

**Rejected.** RattleYard's Linux x86-64 only. Windows: experimental in Blood and its programs cannot be recognised (use WSL2). Intel Macs: Blood only cross-compiles for them.

## 4. Old processors: warn, do not refuse

**Chosen.** On a Linux x86-64 processor without AVX2, the install plan carries a warning. There is none when the file's name says `baseline` or `generic`.

**Why.** Blood compiles for x86-64-v3 by default, but a project can build for any processor with `BLOOD_CPU=generic`, and nothing in the file tells which it did.

**Rejected.** RattleYard's refusal.

## 5. An access label read from the project

**Chosen.** The registry reads the app's `package.blood` at the release's tag: its `caps` list, whether it has `ffi`, whether a dependency is given `allow_ffi` and whether it uses other packages of its own project. For an app that would be limited it also looks for `allow_ffi` in each `workspace.blood` beside or above that file, and in the `package.blood` beside one. What it does not understand as Blood does, such as a raw string, makes the access unknown. From that comes **Limited access**, **Partly limited**, **Full access** or **Access unknown** ([what each means](../../CONTRIBUTING.md#what-an-app-may-use)). Blood's compiler checks the limit; BloodBath does not repeat the check, and it is not a sandbox.

**Why.** Blood has no proofs; `caps` is its comparable promise. A label read at each release does not go stale.

**Rejected.** RattleYard's proof label: a claim written by hand, with a quote, about one release.

## 6. Anomaly's tools come from Anomaly's release feed

**Chosen.** A manifest with `anomaly = "<tool>"` takes the release from `https://anoma.ly/release/<tool>/cli/stable.json`: the `linux-x64-baseline`, `linux-arm64` and `macos-arm64` files. The feed is refused unless its `schema` is 1 and every path is under the tool's own files. Only these apps may share a repository. Stars, license and ids still come from GitHub. Their access is unknown, because the feed does not name the source a release was built from.

**Why.** Anomaly's own tools live in `anomalyco/blood` and are not on GitHub Releases.

**Rejected.** A fixed download URL with a pinned SHA-256 in the manifest. That override is gone.

## 7. Asleep until launch

**Chosen.** Nothing publishes, deploys or runs on a schedule unless the repository variable `BLOODBATH_LIVE` is `true`, or someone starts it by hand. The website also needs `BLOODBATH_SITE`.

**Why.** Nothing is launched.

**Rejected.** Workflows that run by themselves from the first push.

## 8. No build from source

**Chosen.** BloodBath installs the files projects release.

**Why.** It offers only files that the registry has read and had scanned. A file built on your computer would be neither.

**Rejected.** Cargo, as in Rustyard, and `blood build`.

## 9. Full facts in the first index

**Chosen.** The first index gets each repository's stars and GitHub ids. RattleYard's special case for an app with no GitHub id is gone. A count of 0 stars is still read as not known.

**Why.** RattleYard's first index was made by hand and lacked them.

**Rejected.** Keeping code for an index without them where nothing needs it.

## 10. One Worker for the website and the API

**Chosen.** One Cloudflare Worker serves the website's files and answers the API beside them, under `https://hadeychaker.com/bloodbath` for now. `SITE` in `crates/core/src/api.rs` is the one place for the address. The Site workflow deploys both, in a job that alone sees the token.

**Why.** The Worker reads the index from the files deployed with it, so a new index is a new deployment and nothing needs refreshing.

**Rejected.** GitHub Pages for the files, with a Worker that looked for a new index every 10 minutes.
