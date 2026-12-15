"""Preserve upstream source files byte for byte while lowering complex guards."""
from pathlib import Path
import collections
import re

guards = {
    "vendor/route/codec.lsrk": ("h[5]==0", "depth<=128"),
    "vendor/route/index.lsrk": ("rtLen(a: todo, h: h)>=2 and h[5]==0", "best>=0"),
    "vendor/route/table.lsrk": ("h[5]==0", "row>=0"),
}

def join(paths):
    parts = []
    for path in paths:
        body = Path(path).read_text()
        if path in guards:
            cond, invariant = guards[path]
            old = f"  while {cond}:\n    invariant {invariant}\n"
            new = f"  while true:\n    invariant {invariant}\n    if not ({cond}): break\n"
            assert body.count(old) == 1, path
            body = body.replace(old, new)
        parts.append(body)
    source = "\n".join(parts)
    names = collections.Counter(re.findall(r"^(?:pub )?(?:fn|record|sum|const) (\w+)", source, re.M))
    assert not (dupes := [n for n, count in names.items() if count > 1]), dupes
    return source
