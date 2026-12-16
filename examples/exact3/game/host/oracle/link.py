"""Use Cargo's actual artifacts, independent of its directory layout."""
import json
import os
from pathlib import Path
import subprocess
import sys

task = sys.argv[1]
build = "integrated" if task.startswith("integrated-") else "stock"
root = Path(__file__).resolve().parent
libraries = {}
for line in Path(build + "-artifacts.jsonl").read_text().splitlines():
    msg = json.loads(line)
    if msg["reason"] == "compiler-artifact":
        for path in msg["filenames"]:
            if path.endswith(".rlib"):
                libraries[msg["target"]["name"]] = Path(path)
args = ["rustc", "--edition", "2021", "-O", "-C", "overflow-checks=yes"]
for name, path in libraries.items():
    args += ["-L", "dependency=" + str(path.parent), "--extern", f"{name}={path}"]
args += ["-L", "native=" + os.environ.get("GH_ARCHIVE", os.environ["GH_WORK"])]
if task.endswith("-constants"):
    args += ["constants.rs", "-o", task]
elif task == "stock":
    args += ["-l", "static=host", root / "check.rs", "-o", "diff"]
elif task == "answers":
    args += ["-Awarnings", "vectors.rs", "-o", "vectors"]
else:
    args += ["--test", root / "adapter/probes.rs", "-o", "integrated-mutant" if task == "integrated-mutant" else build + "-probes"]
subprocess.run(args, check=True)
