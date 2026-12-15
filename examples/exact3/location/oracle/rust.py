"""Link the exact release artifacts Cargo selected, even with an existing target cache."""
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path(os.environ["RUST_TREE"])
s = Path(os.environ["S"])
name = sys.argv[1]
artifacts = subprocess.check_output(
    ["cargo", "build", "--offline", "--locked", "--release", "-p", "exact-location",
     "--message-format=json"], cwd=root, text=True)
libs = {}
for line in artifacts.splitlines():
    msg = json.loads(line)
    if msg["reason"] == "compiler-artifact":
        for path in msg["filenames"]:
            if path.endswith((".rlib", ".so", ".dylib")):
                libs[msg["target"]["name"]] = Path(path)
args = ["rustc", "-C", "panic=abort", "-C", "lto=thin", "--edition=2021", "-O",
        "--extern", f"exact_location={libs['exact_location']}", "-o", s/name]
for directory in sorted({p.parent for p in libs.values()}):
    args.extend(["-L", f"dependency={directory}"])
if name == "harvest":
    args.extend([s/"harvest.rs", "-C", "debug-assertions=yes", "--extern", f"serde={libs['serde']}"])
else:
    args.extend([Path(__file__).resolve().with_name(name+".rs"), "-C", f"link-arg={s/'location.o'}"])
subprocess.run(args, cwd=root, check=True)
