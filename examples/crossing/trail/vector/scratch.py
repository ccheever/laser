"""Propagate only the vector scratch declarations for this experiment."""
# @ref LLP 0049.017.011#replacing-the-reader
from pathlib import Path
import sys


def scratch(text):
    line, = [line for line in text.splitlines() if line.strip().startswith("clobber ")]
    names = [x.strip() for x in line.split("clobber ", 1)[1].split(",")]
    if len(names) != len(set(names)) or not all(names):
        raise ValueError("invalid clobber list")
    return line, names


dest, reader, *sources = map(Path, sys.argv[1:])
_, effects = scratch(reader.read_text())
added = [reg for reg in effects if reg.startswith("v")]
if not added:
    raise ValueError("expected a vector reader")
for src in sources:
    before = src.read_text()
    line, old = scratch(before)
    if set(old).intersection(added) or set(effects) - set(added) - set(old):
        raise ValueError("unexpected scalar or vector scratch")
    new = line + "," + ",".join(added)
    after = before.replace(line, new, 1)
    target = dest / src.name
    target.write_text(after)
    text = target.read_text()
    current, names = scratch(text)
    if names != old + added or text.replace(current, line, 1) != before:
        raise ValueError("caller changed outside scratch declaration")
    print(src.name, "added", *added)
