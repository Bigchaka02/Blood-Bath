# Changelog

Nothing has been released.

## Unreleased

What BloodBath changed against [RattleYard](https://github.com/Bigchaka02/RattleYard), from which it was imported.

### Names and look

- The tree was written from RattleYard by a script: RattleYard is BloodBath, Rattle is Blood, Molt is Transfuse, and Mojave green is blood red. The script is gone; `tools/upstream/rebrand.py` now only checks that no old name is left.
- A new logo and art: taps filling bathtubs, on the website and in the window.
- RattleYard's catalogue, documents of its own history and import from Rustyard were left out.

### Catalogue

- The first 113 apps.
- A partial alternative needs `compared_on` only when someone ran both programs. Without it the comparison is said to be from the documentation.
- Credits name RattleYard and Rustyard ([NOTICE.md](../NOTICE.md)).

### Blood programs

- A Linux or Mac program is recognised as Blood's by its section of source places or by the text Blood's runtime prints.
- An app is all Blood or **Partly Blood**, counting every program in its downloads. Native and mixed are gone.
- The `blood` field of app records is `all`, `partly` or `null`.

### Platforms and processors

- One file each for Linux x86-64, Linux ARM64 and Macs with Apple silicon, each read and scanned before it is offered. RattleYard listed Linux x86-64 only.
- A program counts only on the system Blood compiled it for.
- Lists and suggestions on your computer leave out apps with no file for it.
- When two apps have the same command, installing the second names the first.
- Files and updates are offered only on the system they are for.
- A processor without AVX2 is warned before installing instead of refused.

### Website and API

- The website and the API are built for `https://hadeychaker.com/bloodbath`, for now.
- API records have `works_on`, which says "Linux (x86-64)" when there is no file for Linux on ARM64.
- One Cloudflare Worker serves both. GitHub Pages and the Worker's 10-minute refresh of the index are gone.

### Releases and workflows

- The Release workflow builds for Linux x86-64, Linux ARM64 and Apple silicon. The universal Mac bundle is gone.
- CI also tests on Linux ARM64 and macOS, and Compat installs apps on all three systems.

### Access label

- **Limited access**, **Partly limited**, **Full access** and **Access unknown** replace the proof labels. The registry reads them from the project's `package.blood` at the release's tag.
- The feature `limited-access` replaces `proofs-checked`. A claim file may not name it.
- The `access` field of app records replaces `proof`, and the website page `/access/` replaces `/proofs/`.
- Claims no longer name a release, and the stale-claim reports are gone.
- Manifests can name the `package.blood` of their program with `package`.
- An app that uses other packages of its project, or whose project approves native code elsewhere, is Partly limited.

### Anomaly's tools

- Manifests can take a release from Anomaly's release feed with `anomaly`. Only these apps may share a repository.
- The fixed-URL download with a pinned SHA-256 is gone from manifests.
