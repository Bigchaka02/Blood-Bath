# Plan

## Objective

Do for [Blood](https://github.com/anomalyco/blood) what RattleYard does for Rattle and Rustyard does for Rust: search by the program you already use, see the alternatives, install, update and remove them, replace an old command name and scan the computer, with a website, a REST API and MCP servers.

## Steps

| Step | What it delivers | State |
|---|---|---|
| 1. Import | RattleYard renamed by script | Done |
| 2. Blood rules | Recognising Blood programs, three platforms, the processor warning, the access label, Anomaly's release feed | Done |
| 3. First catalogue | 113 apps in the registry | Done |
| 4. Brand, website, workflows | New logo and art, BloodBath's own builds for Linux x86-64, Linux ARM64 and Apple silicon Macs, website and workflows that say what is true of BloodBath | Done |
| 5. Reviews | [Findings and their fixes](../reviews/README.md) | Done |
| 6. Docs and final check | Documentation, README, a last run of everything | Done |

What is left is the launch. On GitHub only the checks on the pull request to `main` have run. Nothing has been published or deployed, and no release has been built.

The [decisions](../decisions/README.md) say what was chosen and why. The [changelog](../changelog.md) says what differs from RattleYard.

## Before a launch

Nothing is published or deployed. Follow the [launch guide](../guides/launch.md). In short:

1. Put the code on `main`.
2. Add the VirusTotal and Anthropic keys.
3. Run the New app check on every listed app. No app has been through VirusTotal, a source review or a sandbox.
4. Build the first index and test the installs.
5. Make the repository public, if it is not, and make the first release.
6. Set `BLOODBATH_LIVE` to `true`.

For the website and the API, at `https://hadeychaker.com/bloodbath` for now, the owner also needs a Cloudflare token ([launch guide](../guides/launch.md#optional-the-website-and-the-api)).
