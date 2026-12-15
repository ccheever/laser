"""Link the stock oracle using only artifacts advertised by this Cargo run."""
import json
import subprocess
import sys
from pathlib import Path

oracle = Path(__file__).resolve().parent
program = sys.argv[1]
assert program in {"bench", "vectors", "fuzz"}
deps = set()
syntax = []
for line in Path("artifacts.jsonl").read_text().splitlines():
    event = json.loads(line)
    if event["reason"] != "compiler-artifact":
        continue
    for name in event["filenames"]:
        path = Path(name)
        if path.suffix != ".rlib":
            continue
        assert path.is_file(), path
        if event["target"]["name"] == "contract_syntax":
            syntax.append(path)
        else:
            deps.add(path.parent)
[lib] = syntax
args = [arg for directory in sorted(deps) for arg in ("-L", f"dependency={directory}")]
subprocess.run(["rustc", "--edition", "2024", "-O", "-C", "panic=abort", "-C", "lto=thin",
                oracle / f"{program}.rs", *args, "--extern", f"contract_syntax={lib}",
                "-L", Path.cwd(), "-l", "static=tree", "-o", program], check=True)
