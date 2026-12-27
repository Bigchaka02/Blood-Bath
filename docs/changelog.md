# Changelog

Nothing has been released.

## Unreleased

What BloodBath changed against [RattleYard](https://github.com/Bigchaka02/RattleYard), from which it was imported.

### Names and look

- The tree was written from RattleYard by `tools/upstream/rebrand.py`: RattleYard is BloodBath, Rattle is Blood, Molt is Transfuse, and Mojave green is blood red.
- RattleYard's catalogue, documents of its own history and import from Rustyard were left out.
- Credits name RattleYard and Rustyard ([NOTICE.md](../NOTICE.md)).

### Blood programs

- A program is recognised by the mark Blood's compiler leaves in Linux and Mac programs.
- An app is all Blood or **Partly Blood**. Native and mixed are gone.
- The `blood` field of app records is `all`, `partly` or `null`.

### Platforms and processors

- One file each for Linux x86-64, Linux ARM64 and Macs with Apple silicon, each read and scanned before it is offered. RattleYard listed Linux x86-64 only.
- A processor without AVX2 is warned before installing instead of refused.

### Access label

- **Limited access**, **Partly limited**, **Full access** and **Access unknown** replace the proof labels. The registry reads them from the project's `package.blood` at the release's tag.
- The feature `limited-access` replaces `proofs-checked`. A claim file may not name it.
- The `access` field of app records replaces `proof`, and the website page `/access/` replaces `/proofs/`.
- Claims no longer name a release, and the stale-claim reports are gone.
- Manifests can name the `package.blood` of their program with `package`.

### Anomaly's tools

- Manifests can take a release from Anomaly's release feed with `anomaly`. Only these apps may share a repository.
- The fixed-URL download with a pinned SHA-256 is gone from manifests.
