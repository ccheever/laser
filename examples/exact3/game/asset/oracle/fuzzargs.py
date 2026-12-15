"""Link arguments for fuzz.rs: the stock crate and the K overlay crate side by side."""
import json
import os
from pathlib import Path

scratch = Path(os.environ["S"])
names = {"exact_game_asset": "", "exact_game_core": "_core", "exact_gpu_device": "_gpu"}
with (scratch / "fuzz.args").open("w") as args:
    for mode, prefix in (("stock", "stock"), ("asset", "k")):
        paths, libraries = set(), {}
        for line in (scratch / (mode + ".jsonl")).read_text().splitlines():
            message = json.loads(line)
            if message["reason"] != "compiler-artifact":
                continue
            for filename in message["filenames"]:
                path = Path(filename)
                if path.suffix in {".rlib", ".rmeta", ".so", ".dylib"}:
                    paths.add(path.parent)
                if path.suffix == ".rlib":
                    libraries[message["target"]["name"]] = path
        for path in sorted(paths):
            print("-L", "dependency=" + str(path), sep="\n", file=args)
        for name, suffix in names.items():
            alias = ("kport" if prefix == "k" else "stock") if not suffix else prefix + suffix
            print("--extern", f"{alias}={libraries[name]}", sep="\n", file=args)
    print("-L", str(scratch), sep="\n", file=args)
