"""Replay a kmutate copy. Only sibling dependencies come from the API tree."""
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile


def sources(base):
    return [base / p for p in (base / "SOURCES").read_text().splitlines() if p]


def join(api, core, group, compact=False):
    # The group runner lends published snapshots to isolated API copies.
    base = api.parents[1] / "base/snapshot"
    if not base.is_dir():
        base = Path(os.environ["BASE_SNAPSHOTS"])
    latest = max((p for p in base.iterdir() if p.name.isdigit() and p.is_dir()),
                 key=lambda p: int(p.name))
    paths = [api / p for p in core]
    for name in ("lengths", "lists", "tree", "graph"):
        if name == "tree":
            paths.append(latest / "text.lsrk")
        paths.extend(sources(api / name))
    if not compact:
        for path in paths:
            rel = path.relative_to(api) if api in path.parents else None
            if rel and "vendor/base/" in rel.as_posix():
                suffix = rel.parts[rel.parts.index("base")+1:]
                if suffix[0].isdigit():
                    suffix = suffix[1:]
                if path.read_bytes() != latest.joinpath(*suffix).read_bytes():
                    raise ValueError(f"{rel} differs from base snapshot {latest.name}")
                print(rel, "matches base snapshot", latest.name)
        print("tree validator from base snapshot", latest.name)
    dependencies = "\n".join(p.read_text() for p in paths)
    local = "\n".join(p.read_text() for p in [
        *sources(group), group / "oracle/transport.lsrk", group / "oracle/wire.lsrk"])
    if compact:
        local += "\n" + (group / "oracle/private.lsrk").read_text()
        # A fault needs only the transitive declarations used by this group.
        # Keep each definition verbatim, including its attributes, in link order.
        pattern = r"^(?:@[^\n]+\n)*(?:pub )?(?:fn|const|record|sum|owner) (\w+)"
        starts = list(re.finditer(pattern, dependencies, re.M))
        definitions = {m[1]: dependencies[m.start():n.start() if n else None]
                       for m, n in zip(starts, starts[1:] + [None])}
        needed = set(re.findall(r"\w+", local))
        pending = list(needed)
        while pending:
            name = pending.pop()
            if name in definitions:
                more = set(re.findall(r"\w+", definitions[name])) - needed
                pending.extend(more)
                needed.update(more)
        dependencies = "".join(v for k, v in definitions.items() if k in needed)
    src = dependencies + "\n" + local
    names = re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) (\w+)", src, re.M)
    assert len(set(names)) == len(names), "duplicate joined symbol"
    return src


def encode(rows):
    b = bytearray()
    for w, d in rows:
        assert len(w) <= 128 and len(d) <= 32
        b.extend(struct.pack(f"<BB{len(w)+len(d)}Q", len(w), len(d), *w, *d))
    return b


if __name__ == "__main__":
    group = Path.cwd()
    api = Path(os.environ["LEAF_API_DIR"]).resolve()
    sys.path.insert(0, str(api / "oracle"))
    from run import SOURCES, LASER, build, run
    src = join(api, SOURCES, group, compact=True)
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "fault.lsrk"
        wasm = path.with_suffix(".wasm")
        cases = path.with_suffix(".bin")
        path.write_text(src)
        rows = (group / "oracle/vectors.jsonl").read_text().splitlines()
        cases.write_bytes(encode(map(json.loads, rows)))
        build(path, "wasm32", ["-o", wasm])
        assert int(run("node", group / "oracle/wasm.mjs", wasm, cases, capture=True)) == len(rows)
