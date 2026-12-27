# Packaging

BloodBath is released for the systems whose Blood programs it lists: Linux x86-64, Linux ARM64 and Macs with Apple silicon. The Release workflow ([`release.yml`](../.github/workflows/release.yml)) builds every file below, each on a machine of its own system, and puts them in a **draft** release on GitHub. A maintainer reads the draft and publishes it by hand. No release has been made yet.

| File | What it is |
|---|---|
| `bloodbath-<tag>-<system>.tar.gz` | The program with its window and every command, for `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` (both need glibc 2.35 or newer) and `aarch64-apple-darwin` |
| `bloodbath-cli-<tag>-<system>.tar.gz` | Only the commands, for `x86_64-unknown-linux-static`, `aarch64-unknown-linux-static` (static programs for any distribution) and `aarch64-apple-darwin`. `site/install.sh` installs this one |
| `bloodbath_<version>-1_<amd64 or arm64>.deb`, `bloodbath-<version>-1.<x86_64 or aarch64>.rpm` | Linux only: the program with its window as a package, with a menu entry. Made by `cargo xtask packages` from `nfpm.yaml` and `linux/` |
| `<file>.sha256`, `SHA256SUMS` | Checksums of each file, and of all of them |

The files of a public repository also get a build attestation, which `gh attestation verify <file> -R Bigchaka02/Blood-Bath` checks. GitHub offers none for a private one.

**Updates.** An installed copy hears of a new version from the registry index and finds its file by these names, so do not change them: `crates/xtask/tests/release.rs` fails if `install.sh` or the updater no longer finds them. A copy from the `.deb` or `.rpm` does not replace itself. There is no package repository, so people download the newer package.

**To make a release:**

1. Check that the Registry workflow has published an index. The program carries it, and without one the release stops.
2. `cargo xtask set-version <version>`, and merge that.
3. Run the Release workflow by hand, or push the tag `v<version>` once BloodBath is live. The tag must match the version.
4. Read the draft, then publish it. The files of a published release never change.
5. Run the Registry workflow, or wait for its next run: that tells installed copies.

The Mac programs are not signed or notarized, so macOS stops a copy downloaded with a browser until its user allows it in System Settings, under Privacy & Security.

There are no builds for Windows or for Macs with an Intel processor, and no Homebrew, Scoop, WinGet, AUR or Nix packages.
