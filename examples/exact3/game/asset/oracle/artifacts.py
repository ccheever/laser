"""Use Cargo's actual artifacts, including the pinned per-crate output paths."""
import json
import os
from pathlib import Path
import sys

scratch = Path(os.environ["S"])
mode = sys.argv[1]
paths = set()
libraries = {}
for line in (scratch / (mode + ".jsonl")).read_text().splitlines():
    message = json.loads(line)
    if message["reason"] != "compiler-artifact":
        continue
    name = message["target"]["name"]
    for filename in message["filenames"]:
        path = Path(filename)
        if path.suffix in {".rlib", ".rmeta", ".so", ".dylib"}:
            paths.add(path.parent)
        if path.suffix == ".rlib":
            libraries[name] = path
        if mode == "overlay" and name == "exact_game_core" and path.suffix == ".rmeta":
            # The derived client also needs the hashed name of the root rlib.
            hashed = path.with_suffix(".rlib")
            if hashed.exists():
                (scratch / hashed.name).symlink_to(hashed)

with (scratch / (mode + ".args")).open("w") as args:
    for path in sorted(paths):
        print("-L", "dependency=" + str(path), sep="\n", file=args)
    for name in (["exact_game_core", "exact_game_asset"] if mode == "stock" else ["exact_game_core"]):
        print("--extern", f"{name}={libraries[name]}", sep="\n", file=args)
if mode == "overlay":
    with (scratch / "macro.args").open("w") as args:
        for name in ("proc_macro2", "syn", "quote"):
            print("--extern", f"{name}={libraries[name]}", sep="\n", file=args)
