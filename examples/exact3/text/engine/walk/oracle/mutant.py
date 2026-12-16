"""Replay committed vectors in a private directory for each kmutate copy."""
import os
import runpy
import shutil
import subprocess
import sys
from pathlib import Path

if os.environ.get("WALK_ARENA") == "owner":
    runpy.run_path("oracle/owner_sweep.py", run_name="__main__")
    sys.exit(0)

root = Path.cwd()
scratch = root / ("trial_" + sys.argv[1])
scratch.mkdir()
os.environ["TMPDIR"] = str(scratch)
sys.path.insert(0, os.environ["WALK_SUPPORT"])
import section
from assemble import here, link_contracts
from groups import fragment

section.folder = root / "oracle"
plan = runpy.run_path(str(section.folder / "stage.py"), init_globals={})
for name in plan["probes"]:
    shutil.copy(section.folder/"vectors"/(name+".bin"), scratch)
body, counts, digests = section.replay(plan)
source = "\n".join(fragment(here / path) for path in plan["support"])+"\n"
source += "\n".join(fragment(root / file) for file in (root/"join.txt").read_text().splitlines())+"\n"
if os.environ.get("WALK_ARENA")=="arena":
    source += "\n".join(fragment(here / path) for path in plan["arena_support"])+"\n"
    source += fragment(root/"arena.lsrk")
    body = (root/"oracle/arena_test.lsrk").read_text()
(scratch/"trial.lsrk").write_text(link_contracts(source)+body)
if sys.argv[1] == "native":
    from run import test
    test((scratch/"trial.lsrk").read_text(), "trial")
    sys.exit(0)
subprocess.run([os.environ["LASER"],"build","trial.lsrk","--release","--lean",
                "--target=wasm32","-o","replay.wasm"],check=True,cwd=scratch)
subprocess.run(["node", here/"oracle/wasm.mjs"],check=True,cwd=scratch)
