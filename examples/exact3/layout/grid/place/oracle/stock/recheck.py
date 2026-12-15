"""Rebuild the mutated working copy and compare with the committed vectors."""
from pathlib import Path
import sys

sys.path.insert(0, "oracle")
import check as c
from growth import scaled_growth
from linker import configure

configure(c.work)

oracle = Path("oracle")
suite = c.phase_helpers() + (oracle / "edges.lsrk").read_text() + (oracle / "replay.lsrk").read_text()
suite += scaled_growth() + (oracle / "stock/limits.lsrk").read_text()
boundary = (oracle / "stock/boundaries.txt").read_text().splitlines()
boundary += (oracle / "stock/extent_boundaries.txt").read_text().splitlines()
suite += "\n".join(c.replay(boundary))
for name in ("line_test", "extent_test", "cell_replay", "phase_replay"):
    suite = suite.replace("fn gd_" + name + "(", "pub fn gd_" + name + "(")
src = c.work / "recheck.lsrk"
src.write_text(c.source() + c.native() + suite.replace("pub fn test_gd_", "pub fn gd_check_"))
wasm = c.work / "recheck.wasm"
c.run(c.laser, "build", src, "--target=wasm32", "--lean", "--release", "-o", wasm)
checks = suite.count("pub fn test_gd_")
c.run("node", "oracle/stock/wasm.js", wasm, checks)
c.run("node", "oracle/wasm.js", wasm)
rows = (oracle / "vectors.txt").read_text().splitlines()
count = sum(r.startswith(("phase ", "cells ")) for r in rows)
assert count and int(c.run("node", "oracle/stock/arenas.js", wasm)) == count
