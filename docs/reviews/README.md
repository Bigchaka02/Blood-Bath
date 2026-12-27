# Reviews

For the next maintainer. Two reviews were made before launch: one for bugs, one for waste.

## Bug review

13 findings, all fixed but one.

| Finding | How it was closed |
|---|---|
| An app could be labelled **Limited access** although its project approved native code elsewhere | The registry also reads each `workspace.blood` beside or above the app's `package.blood`, and the `package.blood` beside one, such as the root's. An app that uses other packages of its own project is Partly limited (`access.rs`, `bloodbath-registry/resolve.rs`) |
| A raw string could hide `ffi` from the reader of `package.blood` | Raw strings and names, `"""` blocks, character literals and a lone carriage return are not read at all: the access is unknown (`access.rs`) |
| A file could be offered for the wrong processor | A program counts only on the system Blood compiled it for. One file picked for two systems that works on one is refused until the manifest says which with `arches` (`blood.rs`, `bloodbath-registry/compiled.rs`) |

**Open.** Search on Linux ARM64 still lists apps that have only x86-64 files, and installing one ends in a clear error. Left because it needs about 15 changes in 7 files.

## Optimization review

8 findings, 7 done.

**Not done.** The Bazel rules in the app check (`crates/app-check/src/flags.rs`) stay: an odd build file is what a malware check should notice.

The fixes are in the commits "Never call an app limited when its project can go past the limit" and "Close the last hole in the access label and drop leftovers".
