"""Rebuild the standalone Windows job and its Win64 call frame."""
import csv
import hashlib
import os
from pathlib import Path
import runpy
import shlex
import shutil
import subprocess
import sys

laser = os.environ["LASER"]
d = Path(os.environ["TMPDIR"]) / "nt"
d.mkdir(exist_ok=True)
source = "shared/fs_nt.lsrk"


def run(*args, check=True):
    print(shlex.join(map(str, args)))
    return subprocess.run(args, check=check).returncode


def rows(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(r):
    return tuple(r[k] for k in ("file", "line", "was", "became"))


run(laser, "build", source, "--release", "--lean", "--emit-abi", d / "abi")
run(laser, "verify", source, "--target=native64", "--lean")
run("python3", "-u", "oracle/nt_fault.py", "--negative")
run("bash", "oracle/nt_compare.sh")
live = runpy.run_path("oracle/nt_live.py")
assert live["c"].sizeof(live["Job"]) == 160 and live["c"].sizeof(live["Info"]) == 48
missing = [t for t in ("lld-link", "llvm-dlltool", "llvm-readobj") if not shutil.which(t)]
if missing:
    print("Win64 link skipped, missing", *missing)
else:
    run("bash", "oracle/nt_link.sh")
    print("Win64 DLL sha256", hashlib.sha256((d / "fs_nt.dll").read_bytes()).hexdigest())
    if sys.platform == "win32":
        run(sys.executable, "oracle/nt_live.py", d / "fs_nt.dll")
if sys.platform != "win32":
    print("Live NT skipped on", sys.platform)

path = d / "mutations.tsv"
path.unlink(missing_ok=True)
code = run("kmutate", source, "--root", ".", "--run", "python3 oracle/nt_fault.py",
           "--jobs", "2", "--timeout", "90", "--out", path, check=False)
sample = rows(path)
assert sample and all(r["result"] in ("refused", "SURVIVED") for r in sample)
seen = {key(r) for r in sample if r["result"] == "SURVIVED"}
expected = {key(r) for r in rows("mutation-survivors.tsv") if r["file"] == source and r["reason"]}
assert code == int(bool(seen)) and seen == expected, (code, seen, expected)
print(len(sample), "kmutate faults,", len(sample)-len(seen), "refused,", len(seen), "survived")
