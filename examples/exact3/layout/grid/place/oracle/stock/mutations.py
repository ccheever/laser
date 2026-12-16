"""Refuse independently missing release batches using the same queue comparison."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path(tempfile.mkdtemp(dir=os.environ["CARGO_TARGET_DIR"]))
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--output", type=Path, default=root / "mutations.tsv")
report = parser.parse_args().output
stage = root / "place"
shutil.copytree(Path.cwd(), stage)
shutil.copyfile("../shared.lsrk", root / "shared.lsrk")
shutil.copytree(Path("..") / "shared", root / "shared")
owner = stage / "owner.lsrk"
original = owner.read_text()
results = []
for i, size in enumerate(["heap.len", "store.wide", "s.cursors", "inline_keys", "block_keys"]):
    old = f"sizes[{i}]={size}"
    new = f"sizes[{i}]=0"
    assert original.count(old) == 1
    owner.write_text(original.replace(old, new))
    p = subprocess.run([sys.executable, "oracle/stock/retire.py"], cwd=stage,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    assert p.returncode and "unequal release queue lengths" in p.stdout, p.stdout
    print(old, "refused", flush=True)
    results.append(f"{old}\t{new}\trefused")
report.write_text("\n".join(results) + "\n")
print("Retirement mutations", report)
