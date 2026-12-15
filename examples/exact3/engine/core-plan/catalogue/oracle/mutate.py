"""Run from a fresh kmutate copy. The frozen schema stays outside that copy."""
import os, subprocess, sys
from pathlib import Path
from join import join
from replay import tests

suite=tests(Path("oracle/vectors.tsv").read_text())
Path("mutant.lsrk").write_text(join(os.environ["CP_TYPES"])+suite)
subprocess.run([os.environ["LASER"],"build","mutant.lsrk","--release","--lean","--target=wasm32","-o","mutant.wasm"],check=True)
subprocess.run(["node","oracle/wasm.js","mutant.wasm",str(suite.count("pub fn test_"))],check=True)
