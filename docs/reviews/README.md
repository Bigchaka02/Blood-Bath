# Reviews

For the next maintainer. Two reviews were made before launch: one for bugs, one for waste.

## Bug review

13 findings, all fixed.

| Finding | How it was closed |
|---|---|
| An app could be labelled **Limited access** although its project approved native code elsewhere | The registry also reads each `workspace.blood` beside or above the app's `package.blood`, and the `package.blood` beside one, such as the root's. An app that uses other packages of its own project is Partly limited (`access.rs`, `bloodbath-registry/resolve.rs`) |
| A raw string could hide `ffi` from the reader of `package.blood` | Raw strings and names, `"""` blocks, character literals and a lone carriage return are not read at all: the access is unknown (`access.rs`) |
| A file could be offered for the wrong processor | A program counts only on the system Blood compiled it for. One file picked for two systems that works on one is refused until the manifest says which with `arches` (`blood.rs`, `bloodbath-registry/compiled.rs`) |

One was left open at the time and fixed later: on Linux ARM64, search listed apps that have only x86-64 files. Lists and suggestions now leave out apps with no file for the computer.

## Optimization review

8 findings, 7 done.

**Not done.** The Bazel rules in the app check (`crates/app-check/src/flags.rs`) stay: an odd build file is what a malware check should notice.

The fixes of the reviews are in the commits "Never call an app limited when its project can go past the limit" and "Close the last hole in the access label and drop leftovers".

## Known limits

- **No file has been scanned by VirusTotal.**
- **Build attestations are unknown** in the committed index. The first published index has to be built without it ([launch guide](../guides/launch.md#4-build-the-first-index)).
- **`/bloodbath?x=1`**, with no slash before the `?`, goes to the other website on the domain ([worker](../../worker/README.md#who-answers-what)).
- **A program built with `--trap abort`** may have neither sign of Blood, and is then not recognised.
