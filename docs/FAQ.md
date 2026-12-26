# FAQ

- [What is BloodBath?](#what-is-bloodbath)
- [Can I use it yet?](#can-i-use-it-yet)
- [Is it made by Anomaly?](#is-it-made-by-anomaly)
- [Which systems does it run on?](#which-systems-does-it-run-on)
- [Why not build apps from source?](#why-not-build-apps-from-source)
- [Is software from BloodBath safe?](#is-software-from-bloodbath-safe)
- [Are the apps proved?](#are-the-apps-proved)
- [What do the proof labels mean?](#what-do-the-proof-labels-mean)
- [Why was an install refused on my computer?](#why-was-an-install-refused-on-my-computer)
- [Does BloodBath collect any data?](#does-bloodbath-collect-any-data)
- [Can AI agents use BloodBath?](#can-ai-agents-use-bloodbath)
- [How do I get my app listed?](#how-do-i-get-my-app-listed)

## What is BloodBath?

A free, open-source app store and package manager for programs made with [Blood](https://github.com/anomalyco/blood), as a desktop app and a command-line tool. It helps you find what can replace a program you already use. It is a fork of [Rustyard](https://github.com/rustyardorg/rustyard).

## Can I use it yet?

Only by [building it from source](INSTALL.md). Nothing is released and no catalogue is published online. The program has [13 apps](../README.md#the-first-13-apps) built in, on Linux x86-64.

## Is it made by Anomaly?

No. BloodBath is unofficial. It is not affiliated with or endorsed by Anomaly or by Rustyard's makers.

## Which systems does it run on?

Linux x86-64 will ship first. On Windows that means WSL2. macOS may come later, if at all. Blood programs need an x86-64-v3 processor (AVX2).

## Why not build apps from source?

A Blood project may also build with `rustc`, but that gives a different program from the one that was proved. So BloodBath installs the files projects release, and does not use Cargo.

## Is software from BloodBath safe?

BloodBath checks where software comes from, not what it does. Being open source or written in Blood does not make software safe. Blood itself is a research preview that is not security audited.

- Downloads come only over HTTPS, from sources in the registry.
- A download is checked against a publisher checksum, a SHA-256 pinned in the registry, or GitHub's upload digest, and BloodBath shows which before you approve. A mismatch deletes the download and installs nothing. With no checksum, you are told it is unverified.
- Archives are unpacked with protection against path traversal and symlink tricks.
- BloodBath never changes or removes a program it did not install.

The first apps have not been through VirusTotal, a source review or a sandbox. Their installs were tested end to end on one Linux machine, but we never started or vetted the programs. The full model is in [How BloodBath works](HOW-IT-WORKS.md#security). To report a vulnerability, see [SECURITY.md](../.github/SECURITY.md).

## Are the apps proved?

That depends on the release, and on what the project says. A program file does not record whether proofs were checked, so BloodBath shows the project's own claim with a link and a quote. No claim means unknown. BloodBath does not repeat the proofs. A claim is about the Linux x86-64 file only, and the command line and window show no label on other systems.

A proved build rules out undefined behaviour under the assumptions Blood lists. It does not rule out bugs. With proofs skipped, even safe code can corrupt memory.

## What do the proof labels mean?

Blood can check, while building a program, mathematical proofs about its code. A project can also skip that. The finished program does not show which happened, so the label reports what the project says.

| Label | In plain words |
|---|---|
| Proofs checked | The project says this release was built with all its proofs checked. That rules out memory errors, as far as Blood's own assumptions hold |
| Partly proved | Part of the app was built without proofs, or is code in another language that proofs do not cover |
| No proofs | The project says it skipped the proofs. Blood's safety guarantees do not apply |
| Proofs unknown | The project does not say, or what it said was about another release. It does not mean the proofs were skipped |

No label means the app is free of bugs or safe to run. BloodBath has not repeated any proof.

## Why was an install refused on my computer?

Every Blood program needs a processor with AVX2 and the rest of x86-64-v3: Intel since Haswell (2013), AMD since Excavator (2015) and every Ryzen. On an older one the program would crash, so BloodBath does not install it.

## Does BloodBath collect any data?

No. There is no account, no telemetry and no background service. BloodBath fetches the registry index and app logos, checks for new versions, and downloads the files you choose to install. The API is built not to log queries.

## Can AI agents use BloodBath?

The code has a local [MCP server](MCP.md) (`bloodbath mcp`) that searches and installs with your approval. A read-only remote server and a [REST API](API.md) are written but not deployed.

## How do I get my app listed?

See [Add an app](../CONTRIBUTING.md#add-an-app). Pull requests open once the repository is public.
