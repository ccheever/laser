from pathlib import Path
import os,subprocess
from generate import trace_tests
from run import sources,replay
src=sources()+"\n"+replay(Path("oracle/wake.tsv").read_text())+trace_tests(Path("oracle/trace.tsv").read_text())
Path("mutation.lsrk").write_text(src)
subprocess.run([os.environ["LASER"],"build","mutation.lsrk","--release","--lean","--target=wasm32","-o","mutation.wasm"],check=True)
assert int(subprocess.check_output(["node","oracle/wasm.js","mutation.wasm"]))==src.count("pub fn test_")
