"""Resolve direct dependencies and search paths from this Cargo invocation."""
import json, subprocess, sys
from pathlib import Path

report, names, *args = sys.argv[1:]
paths = set()
libs = {}
for line in Path(report).read_text().splitlines():
    msg = json.loads(line)
    if msg["reason"] != "compiler-artifact":
        continue
    for filename in msg["filenames"]:
        path = Path(filename)
        if path.suffix in (".rlib", ".rmeta", ".so", ".dylib"):
            paths.add(path.parent)
        if path.suffix == ".rlib":
            libs[msg["target"]["name"]] = filename
for directory in sorted(paths):
    args.extend(["-L", f"dependency={directory}"])
for name in names.split(","):
    args.extend(["--extern", f"{name}={libs[name]}"])
subprocess.run(["rustc", "--edition", "2024", *args], check=True)
