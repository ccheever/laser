"""The replay driver also runs on each disposable mutation copy."""
import os, subprocess, sys
from pathlib import Path
from check import stage, work, root

source = stage()
assert source.count("part[0]=as_u64(value.len)") == 1
subprocess.run(["node","oracle/wasm.js",work/"receipts.wasm","oracle/vectors.json"], check=True)
(work/"mutant.lsrk").write_text(source.replace("part[0]=as_u64(value.len)", "part[0]=0"))
subprocess.run([os.environ["LASER"], "build","mutant.lsrk","--dev","--lean","--target=wasm32","-o","mutant.wasm"],cwd=work,check=True)
p = subprocess.run(["node","oracle/wasm.js",work/"mutant.wasm","oracle/vectors.json"],capture_output=True)
assert p.returncode and b"AssertionError" in p.stderr, p.stderr
print("component mutation refused")
