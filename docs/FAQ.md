# FAQ

- [What is BloodBath?](#what-is-bloodbath)
- [Can I use it yet?](#can-i-use-it-yet)
- [Is it made by Anomaly?](#is-it-made-by-anomaly)
- [Which systems does it run on?](#which-systems-does-it-run-on)
- [Why not build apps from source?](#why-not-build-apps-from-source)
- [Is software from BloodBath safe?](#is-software-from-bloodbath-safe)
- [What do the access labels mean?](#what-do-the-access-labels-mean)
- [Why does it warn about my processor?](#why-does-it-warn-about-my-processor)
- [Does BloodBath collect any data?](#does-bloodbath-collect-any-data)
- [Can AI agents use BloodBath?](#can-ai-agents-use-bloodbath)
- [How do I get my app listed?](#how-do-i-get-my-app-listed)

## What is BloodBath?

A free, open-source app store and package manager for programs written in [Blood](https://github.com/anomalyco/blood), as a desktop app and a command-line tool. It helps you find what can replace a program you already use. It is based on [RattleYard](https://github.com/Bigchaka02/RattleYard), which is a fork of [Rustyard](https://github.com/rustyardorg/rustyard).

## Can I use it yet?

Only by [building it from source](INSTALL.md). Nothing is released and no catalogue is published online. A build from source carries a first catalogue of 113 apps, none of them scanned ([plan](plan/README.md)).

## Is it made by Anomaly?

No. BloodBath is unofficial: not affiliated with Anomaly or Rustyard's makers.

## Which systems does it run on?

It lists apps for Linux x86-64, Linux ARM64 and Macs with Apple silicon. On Windows, use it inside WSL2. It lists no Windows or Intel Mac programs.

## Why not build apps from source?

BloodBath offers only files that the registry has read and had scanned. A file built on your computer would be neither. So it installs the files projects release.

## Is software from BloodBath safe?

BloodBath checks where software comes from, not what it does. Being open source or written in Blood does not make software safe. Blood itself is early pre-alpha.

- Downloads come only over HTTPS, from sources in the registry.
- A download is checked against a publisher checksum, a SHA-256 the registry recorded, or GitHub's upload digest, and BloodBath shows which before you approve. A mismatch deletes the download and installs nothing. With no checksum, you are told it is unverified.
- Archives are unpacked with protection against path traversal and symlink tricks.
- BloodBath never changes or removes a program it did not install.

The first apps have not been through VirusTotal, a source review or a sandbox. The full model is in [How BloodBath works](HOW-IT-WORKS.md#security). To report a vulnerability, see [SECURITY.md](../.github/SECURITY.md).

## What do the access labels mean?

A Blood project can limit what its programs may use, such as files or the network, and Blood's compiler checks that limit. BloodBath shows what the project declares.

| Label | In plain words |
|---|---|
| Limited access | The project limits what the app may use, and the label's note lists it |
| Partly limited | There is a limit, but the app can start other programs, has native code, uses other packages of its project or has a program that is not Blood's |
| Full access | The project sets no limit. That is common, and not a sign of anything bad |
| Access unknown | BloodBath could not read it. That is not the same as full access |

It is not a sandbox, BloodBath has not repeated the compiler's check, and no label means the app is free of bugs or safe to run. Of the 113 apps in the catalogue, 2 are Limited access, 30 Partly limited, 66 Full access and 15 Access unknown.

## Why does it warn about my processor?

Blood builds for processors with AVX2 and the rest of x86-64-v3 (Intel since Haswell, AMD since Excavator and every Ryzen) unless a project chooses otherwise. A program file does not say which it chose, so on an older Linux x86-64 processor BloodBath warns that the app may stop with "Illegal instruction", and still lets you install it.

## Does BloodBath collect any data?

No. There is no account, no telemetry and no background service. BloodBath fetches the registry index and app logos, checks for new versions, and downloads the files you choose to install. The API is built not to log queries.

## Can AI agents use BloodBath?

The code has a local [MCP server](MCP.md) (`bloodbath mcp`) that searches and installs with your approval. A read-only remote server and a [REST API](API.md) are written but not deployed.

## How do I get my app listed?

See [Add an app](../CONTRIBUTING.md#add-an-app). BloodBath has not launched, so pull requests are not checked yet.
