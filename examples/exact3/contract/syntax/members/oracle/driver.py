"""Link the oracle to the artifacts emitted by this invocation of Cargo."""
import json
import os
from pathlib import Path
import subprocess
import sys

profile, driver, output, *args = sys.argv[1:]
dirs = set()
syntax = []
for line in Path(profile + ".json").read_text().splitlines():
    message = json.loads(line)
    if message["reason"] != "compiler-artifact":
        continue
    for filename in message["filenames"]:
        path = Path(filename)
        dirs.add(path.parent)
        if message["target"]["name"] == "contract_syntax" and path.suffix == ".rlib":
            syntax.append(path)
(library,) = syntax
flags = ["-O", "-C", "panic=abort", "-C", "lto=thin"] if profile == "release" else []
for directory in sorted(dirs):
    flags.extend(["-L", f"dependency={directory}"])
subprocess.run(["rustc", "--edition", "2024", *flags, Path(__file__).with_name(driver + ".rs"),
                "--extern", f"contract_syntax={library}", *args, "-o", Path(output).resolve()],
               cwd=os.environ["RUST_TREE"], check=True)
