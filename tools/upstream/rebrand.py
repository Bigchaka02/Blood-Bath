#!/usr/bin/env python3
"""Turns a RattleYard checkout into the tree BloodBath started from.

    rebrand.py <rattleyard checkout> <empty output dir>   write the renamed tree
    rebrand.py --check <tree>                             fail if an old name survives

Same input, same output. The tables below decide what happens; the code under
them leaves out, renames, recolours and formats. Pictures made of pixels (the
logo's .png and .ico) are copied: tools/brand/render.py draws them again.

Needs Python 3.9+, git and rustfmt, nothing else.
"""

import json
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

# ---------------------------------------------------------------- the tables

# RattleYard's own history and catalogue. `/` at the end: everything below.
LEAVE_OUT = [
    "docs/decisions/", "docs/reviews/", "docs/plan/", "docs/guides/", "docs/changelog.md",
    "registry/apps/", "registry/claims/", "tools/upstream/",
]

# Copied as they are: who made what does not change with the name.
UNTOUCHED = ["LICENSE"]

# Only NAMES are applied: data about other people's programs, and their notices.
DATA = ["registry/", "site/programs/", "crates/core/tests/data/", "Cargo.lock", "worker/Cargo.lock"]

# Plain replacements, in this order, in text and in paths.
NAMES = [
    # The repository, where its name is not the project's.
    ("Bigchaka02/RattleYard", "Bigchaka02/Blood-Bath"),
    ('REPO: &str = "RattleYard"', 'REPO: &str = "Blood-Bath"'),
    ("cd RattleYard", "cd Blood-Bath"),
    ("anthropics/rattle", "anomalyco/blood"),
    # Homebrew wants one capital.
    ("class Rattleyard", "class Bloodbath"),
    ("RattleYard", "BloodBath"), ("rattleyard", "bloodbath"), ("RATTLEYARD", "BLOODBATH"),
    # The language. Fields, files and functions named after it follow.
    ("Rattle", "Blood"), ("rattle", "blood"), ("RATTLE", "BLOOD"),
    # The scan of this computer.
    ("moltd", "transfused"), ("Molting", "Transfusing"), ("molting", "transfusing"),
    ("Molt", "Transfuse"), ("molt", "transfuse"),
    ("dissolve-green", "dissolve-red"),
]

# Regular expressions, before NAMES, in everything but DATA.
WORDS = [
    (r" \(a rattle\)", ""),
    (r"Anthropic['’]s Rust-like verified language", "Anomaly's systems language"),
    # Not the key of the Claude API, which the source review uses.
    (r"\bAnthropic\b(?! key)", "Anomaly"), (r"\bby-anthropic\b", "by-anomaly"),
    (r"\bMojave green\b", "blood red"),
    (r"\bGREEN\b", "RED"), (r"\bGreen\b", "Red"), (r"\bgreen\b", "red"),
    (r"\bMoss\b", "Crimson"), (r"\bmoss\b", "crimson"),
]
# Set aside before WORDS: what is still green, or passes.
GREEN_STAYS = r"[Gg]reen (?:only when|for (?:a drop-in|what|Verified)|(?:and|or) amber)|being green"

# Mojave green becomes blood red, light for light and dark for dark. The
# contrasts that text needs are kept; see the comments for what was weighed.
COLOURS = {
    # The brand: 4.5:1 both as text on the dark page and under dark text.
    "7ab51d": "eb4340", "93c93a": "f26a66", "a5d64c": "f58a84", "d6efaa": "fbcfca", "5a8a12": "c92a30",
    "4f7a10": "a3172a", "6b9f1a": "c42a3e", "436a0c": "8a1420", "365507": "74101f", "2f4a08": "5c0a15",
    # Links, on light and on dark.
    "4a7309": "a81a22", "a9d455": "fb9d96", "c4e587": "fdc1bb",
    # Tinted grounds, and the art's.
    "f3f6e9": "fbefec", "e9efd6": "f8e0dc", "dde7c0": "f3cdc8", "c9d3a4": "deb0ab", "a9b97b": "c58d88",
    "1d2115": "200d0e", "1e2118": "231615", "23281a": "2c1918", "12140d": "150b0b", "1b1d17": "1e1615",
    "262b1c": "2f1b1a", "1f2417": "261514", "20261a": "2a1716", "2c3320": "3a2120", "2b3120": "362020",
    "4f5e33": "6e3a37", "3b4727": "522b29",
    # Danger was red, too near the brand now: plum, light and dark.
    "b0412d": "8a2b86", "f07f6c": "e39ae0",
}

# No old name is left, but where the credit is and in the documents.
CHECK = r"rattle|\bmolt|mojave|rustyard|\banthropics/"
CHECK_ALLOWS = [
    "LICENSE", "NOTICE.md", "README.md", "CONTRIBUTING.md", "docs/",
    "packaging/linux/copyright", "crates/core/src/credits.rs", "tools/upstream/rebrand.py",
]

# ------------------------------------------------------------ the machinery


def matches(path, patterns):
    return any(path.startswith(p) if p.endswith("/") else path == p for p in patterns)


def rename(text):
    for old, new in NAMES:
        text = text.replace(old, new)
    return text


def reword(text):
    kept = []

    def keep(m):
        kept.append(m.group())
        return f"\0{len(kept) - 1}\0"

    text = re.sub(GREEN_STAYS, keep, text)
    for old, new in WORDS:
        text = re.sub(old, new, text)
    return re.sub("\0(\\d+)\0", lambda m: kept[int(m.group(1))], text)


def recolour(text):
    def swap(m):
        new = COLOURS.get(m.group(2).lower())
        if new is None:
            return m.group()
        return m.group(1) + (new.upper() if m.group(2).isupper() else new)

    return re.sub(r"(#|0x)([0-9a-fA-F]{6})\b", swap, text)


def sort_lock(text):
    """Cargo keeps packages and dependencies in order; renaming moves ours."""
    head, *packages = text.split("[[package]]\n")

    def deps(m):
        return m.group(1) + "".join(sorted(m.group(2).splitlines(keepends=True))) + "]"

    packages = [re.sub(r"(dependencies = \[\n)((?: .*\n)*)\]", deps, p.rstrip("\n")) for p in packages]
    # A stable sort by name alone keeps cargo's order of versions.
    packages.sort(key=lambda p: re.match(r'name = "(.+)"', p).group(1))
    return head + "\n\n".join("[[package]]\n" + p for p in packages) + "\n"


def without_apps(text):
    index = json.loads(text)
    index["apps"] = []
    return json.dumps(index, indent=2, ensure_ascii=False) + "\n"


def rustfmt(path, text, options):
    done = subprocess.run(["rustfmt", "--edition", "2024", *options], input=text, capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"rustfmt {path}: {done.stderr}")
    return done.stdout


def convert(path, data, options):
    """The new contents of RattleYard's `path`."""
    if matches(path, UNTOUCHED) or b"\0" in data:
        return data
    try:
        text = data.decode()
    except UnicodeDecodeError:
        return data
    if not matches(path, DATA):
        text = recolour(reword(text))
    text = rename(text)
    if path == "registry/index.json":
        text = without_apps(text)
    if path.endswith("Cargo.lock"):
        text = sort_lock(text)
    if path.endswith(".rs"):
        text = rustfmt(path, text, options)
    return text.encode()


def build(source, out):
    if out.exists() and any(out.iterdir()):
        sys.exit(f"{out} is not empty")
    listed = subprocess.run(["git", "-C", source, "ls-files", "-z"], check=True, capture_output=True).stdout
    paths = [p for p in listed.decode().split("\0") if p]
    kept = [p for p in paths if not matches(p, LEAVE_OUT)]
    settings = re.findall(r"(?m)^(\w+) = (.+)$", (source / ".rustfmt.toml").read_text())
    options = ["--config", ",".join(f"{k}={v}" for k, v in settings)]

    def write(path):
        data = convert(path, (source / path).read_bytes(), options)
        target = out / rename(path)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        target.chmod(0o755 if (source / path).stat().st_mode & 0o100 else 0o644)

    with ThreadPoolExecutor() as pool:
        list(pool.map(write, kept))
    print(f"{len(kept)} files written, {len(paths) - len(kept)} left out")


def check(tree):
    listed = subprocess.run(
        ["git", "-C", tree, "ls-files", "-co", "--exclude-standard", "-z"], check=True, capture_output=True
    ).stdout
    paths = sorted(p for p in listed.decode().split("\0") if p and (tree / p).is_file())
    found = []
    for path in paths:
        if matches(path, CHECK_ALLOWS):
            continue
        if re.search(CHECK, path, re.I):
            found.append(f"{path}: the file's name")
        text = (tree / path).read_bytes().decode("utf-8", "ignore")
        for n, line in enumerate(text.splitlines(), 1):
            if m := re.search(CHECK, line, re.I):
                found.append(f"{path}:{n}: {line[max(0, m.start() - 40):m.end() + 40].strip()}")
    if found:
        sys.exit("\n".join(found) + f"\n{len(found)} places still have an old name")
    print(f"{len(paths)} files checked: no old name left")


def main():
    args = sys.argv[1:]
    if len(args) == 2 and args[0] == "--check":
        check(Path(args[1]))
    elif len(args) == 2:
        build(Path(args[0]).resolve(), Path(args[1]).resolve())
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
