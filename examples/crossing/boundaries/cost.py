"""Measure repeated proofs of the same leaf through independent K imports."""
import csv
import json
import os
from pathlib import Path
import subprocess
import sys
import time

LASER = Path(os.environ["LASER"]).resolve()
HERE = Path(__file__).resolve().parent


def build(work, width, trial, proof):
    d = work/f"w{width}_{trial}_{proof}"
    d.mkdir()
    leaf = (HERE/"parts.lsrk").read_text().split("pub fn advance")[0]
    (d/"leaf.lsrk").write_text(leaf)
    imports, calls, summands = [], [], []
    for i in range(width):
        claim = "  ensures result==cut\n" if proof else ""
        (d/f"part{i}.lsrk").write_text(f"""from "leaf.lsrk" import pick

pub fn width{i}(cut,limit:u32)->u32:
  facets no_gc
  requires cut<=limit
{claim}  return pick(a:cut,b:limit)
""")
        imports.append(f'from "part{i}.lsrk" import width{i}')
        calls.append(f"  let v{i}=width{i}(cut:x,limit:x)")
        summands.append(f"v{i}")
    entry = d/"entry.lsrk"
    entry.write_text("\n".join(imports + ["", "pub fn aggregate(x:u32)->u32:",
                      "  facets no_gc"] + calls + ["  return " + "+%".join(summands)])+"\n")
    out = d/"out"
    archive = out/"lib.a"
    start = time.monotonic()
    raw = subprocess.check_output([LASER, "build", entry, "--release", "--portable-blocks",
                                   "--emit-abi", out, "--static-lib", archive, "--json"])
    ms = (time.monotonic() - start)*1000
    units = json.loads(raw)["modules"]
    count = sum(len(m["return_proofs"]) for m in units)
    assert count == width * proof and len(units) == width + 2
    size = sum(p.stat().st_size for p in out.glob("*.return-*"))
    return count, size, archive.stat().st_size, round(ms, 1)


def main(work):
    work.mkdir()
    rows = csv.writer(sys.stdout, lineterminator="\n")
    rows.writerow(["width", "trial", "proofs", "side_bytes", "archive_bytes", "wall_ms"])
    for trial in range(4):
        for width in (1, 4, 8):
            for flag in (trial % 2, 1 - trial % 2):
                rows.writerow([width, trial, *build(work, width, trial, flag)])
                sys.stdout.flush()


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
