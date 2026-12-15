"""Probe the frozen joins without adding any test declarations to production."""
import csv
import os
from pathlib import Path
import re
import subprocess
import tempfile

root = Path(__file__).resolve().parent
crate = root.parent if (root.parent/"vendor").is_dir() else root.parent/"laser/examples/exact3/engine/core-layout"
vendor = crate/"vendor"
rust = Path(os.environ["RUST_TREE"]) if "RUST_TREE" in os.environ else Path(os.environ["LANE_ROOT"])/"rust"
with (crate/"coverage.csv").open() as f:
    partial = {Path(row["rust_path"]).stem for row in csv.DictReader(f) if row["status"]=="partial"}
assert partial == {p.stem for p in root.glob("*.lsrk")}
table = (crate/"BLOCKERS.md").read_text().splitlines()
symbols = {}
for path in vendor.rglob("*.lsrk"):
    for name in re.findall(r"^(?:pub )?fn (\w+)\(", path.read_text(), re.M):
        symbols.setdefault(name, []).append(path)
scratch = Path(os.environ["CARGO_TARGET_DIR"]).parent
with tempfile.TemporaryDirectory(dir=scratch) as d:
    for path in sorted(root.glob("*.lsrk")):
        source = path.read_text()
        symbol = re.search(r"return (\w+)\(", source)[1]
        prefix = "core_" if symbol.startswith("core_") else "la_"
        action = re.sub(r"^(la_layout_job|core_layout_driver|core_text_source)_", "", symbol)
        # Check that the call site and the owner declaration still match
        # the Rust pin, independently of the candidate K spelling.
        row = next(line for line in table if "(repro/"+path.name+")" in line)
        site = int(re.search(r"src/.*?.rs:(\d+)", source)[1])
        assert f"L{site} " in row
        entry = rust/"engine/core-layout/src"/(path.stem+".rs")
        assert action+"(" in entry.read_text().splitlines()[site-1]
        target, line = re.search(r"See (.+?\.rs):(\d+)", row).groups()
        owner = rust/("engine" if target.startswith("core/") else "layout")/target
        assert "fn "+action in owner.read_text().splitlines()[int(line)-1]
        # If a plausible implementation arrives, require a fresh read.
        matches = [s for s in symbols if s.startswith(prefix) and s.endswith("_"+action)]
        # These retire one component, or dump only the simple tree. The
        # pinned operations also cover the job journal, receipts and memo.
        parts = {"la_pages_retire","la_graph_retire","la_line_retire",
                 "la_scene_retire","la_simple_tree_state_text"}
        matches = sorted(set(matches)-parts)
        if matches:
            raise SystemExit(f"Review {path.name} against {matches}")
        base = "engine/core/types.lsrk" if prefix == "core_" else "layout/api/shared.lsrk"
        probe = Path(d)/path.name
        probe.write_text((vendor/base).read_text()+"\n"+source)
        p = subprocess.run([os.environ["LASER"], "check", probe], text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        print(p.stdout.replace(str(probe),path.name).rstrip())
        assert p.returncode and "[LSR0102]" in p.stdout and "1 diags" in p.stdout
        assert f"unknown K function `{symbol}`" in p.stdout
