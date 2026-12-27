#!/usr/bin/env python3
"""Fails if a name of the projects BloodBath was made from survives where
nobody credits them.

    rebrand.py --check <tree>

Needs Python 3.9+ and git, nothing else. The script that made BloodBath's tree
from a RattleYard checkout was this file too: git has it.
"""

import re
import subprocess
import sys
from pathlib import Path

# No old name is left, but where the credit is and in the documents.
CHECK = r"rattle|\bmolt|mojave|rustyard|\banthropics/"
CHECK_ALLOWS = [
    "LICENSE", "NOTICE.md", "README.md", "CONTRIBUTING.md", "docs/",
    "packaging/linux/copyright", "crates/core/src/credits.rs", "tools/upstream/rebrand.py",
]


def matches(path, patterns):
    return any(path.startswith(p) if p.endswith("/") else path == p for p in patterns)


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
    if len(sys.argv) != 3 or sys.argv[1] != "--check":
        sys.exit(__doc__)
    check(Path(sys.argv[2]))


if __name__ == "__main__":
    main()
