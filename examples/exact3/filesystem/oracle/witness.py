"""Require a completed K call for every API operation and both CLI entries."""
import os
import subprocess
from pathlib import Path

seen = set(Path(os.environ["FS_WITNESS"]).read_bytes())
missing = set(range(1, 27)) - seen
if missing:
    raise SystemExit(f"missing K entries {sorted(missing)}")
print(len(seen), "K entries observed")

# A completed K call alone is insufficient. Change both outputs of the
# generated visitor at link time and require the public caller to see them.
env = dict(os.environ, FS_CHALLENGE="1")
env.pop("FS_WITNESS")
p = subprocess.run(["cargo", "run", "--offline", "--locked", "--quiet",
                    "-p", "exact-filesystem", "--example", "challenge"],
                   cwd=Path(env["TMPDIR"])/"overlay", env=env, stdout=subprocess.PIPE, check=True)
if p.stdout != b"Probe/source source\n5\n":
    raise SystemExit(f"visitor ignored K output: {p.stdout!r}")
print("2 visitor outputs verified")
