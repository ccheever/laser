"""Independent Wasm replay in a kmutate copy. Every result is checked."""
import json
import os
from pathlib import Path
import subprocess
import sys

sys.argv.append("replay")
import run
from render import replay

source=run.stage()
tests=replay()
(run.dest/"mutant.lsrk").write_text(source+tests)
subprocess.run([run.laser,"build","mutant.lsrk","--lean","--dev","--target=wasm32","-o","mutant.wasm"],
               cwd=run.dest,check=True)
result=subprocess.check_output(["node","oracle/wasm.js",run.dest/"mutant.wasm"],text=True)
assert int(result)==tests.count("pub fn test_")
