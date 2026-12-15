"""Refuse independently missing release batches using the same queue comparison."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path(tempfile.mkdtemp(dir=os.environ["CARGO_TARGET_DIR"]))
stage = root / "place"
shutil.copytree(Path.cwd(), stage)
shutil.copyfile("../shared.lsrk", root / "shared.lsrk")
patch = stage / "oracle/stock/retirement.patch"
original = patch.read_text()
results = []
for i, size in enumerate(["heap.len", "store.wide", "s.cursors", "inline_keys", "block_keys"]):
    old = f"sizes[{i}]={size}"
    new = f"sizes[{i}]=0"
    assert original.count(old) == 1
    patch.write_text(original.replace(old, new))
    p = subprocess.run([sys.executable, "oracle/stock/retire.py", "--patch"], cwd=stage,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    assert p.returncode and "unequal release queue lengths" in p.stdout, p.stdout
    print(old, "refused", flush=True)
    results.append(f"{old}\t{new}\trefused")
(root / "mutations.tsv").write_text("\n".join(results) + "\n")
print("Retirement mutations", root / "mutations.tsv")
