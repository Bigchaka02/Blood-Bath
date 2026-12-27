# Install and update BloodBath

Nothing is published yet. There are no downloads, no packages, no website, nothing for the install script to fetch and nothing is signed. The only way to get BloodBath today is to build it from source.

## From source

BloodBath is for Linux x86-64, Linux ARM64 and Macs with Apple silicon; on Windows, use WSL2. You need Rust 1.89 or later and git.

```bash
sudo apt install libxkbcommon-dev libwayland-dev   # Linux only: Debian and Ubuntu; other systems name them differently
git clone https://github.com/Bigchaka02/Blood-Bath
cd Blood-Bath
cargo build --release --locked -p bloodbath
```

For the command line only, for terminals, servers and containers, leave out the first line and build with:

```bash
cargo build --release --locked -p bloodbath --no-default-features
```

The code reaches `main` only with the first merge ([launch guide, stage 1](guides/launch.md#1-put-the-code-on-main)). Until then, build in the copy of the code you have. The website shows a shorter command, `cargo install --locked --git https://github.com/Bigchaka02/Blood-Bath bloodbath`, which also builds `main`.

The program is `target/release/bloodbath`. Copy it to a folder on your PATH if you like. On Linux the window needs X11 or Wayland. So far it has been built and tried on Linux x86-64; the Linux ARM64 and Mac builds have not run.

A build from source carries the committed `registry/index.json`: 36 apps, none of them scanned. No catalogue is published online yet.

On an x86-64 processor without AVX2, BloodBath [warns](HOW-IT-WORKS.md#processor) that a Blood program may not run.

## Releases

| System | Plan |
|---|---|
| Linux x86-64 | First release |
| Linux ARM64 | First release |
| Mac with Apple silicon | First release, unsigned |
| Windows | Through WSL2, using a Linux release |

The released window programs for Linux will need glibc 2.35 or newer; the command-line builds will be static. The Mac programs are not signed or notarized, so macOS stops a copy downloaded with a browser until you allow it in System Settings, under Privacy & Security. [packaging/README.md](../packaging/README.md) lists the files.

## Updates

There is no release to update to. Pull the newer source and build again.

The program has code to update itself from GitHub releases and to update the apps it installed. See [Updates](HOW-IT-WORKS.md#updates).

## Remove

Delete the `bloodbath` program. Remove the apps you installed with it first, with `bloodbath uninstall <app>`. [Where files go](HOW-IT-WORKS.md#where-files-go) lists its folders.
