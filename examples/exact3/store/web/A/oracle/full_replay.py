"""Run all recorded vectors on the mutated copy when the file suite passes."""
import gzip
import os
from pathlib import Path
import subprocess as sp

root = Path(os.environ["A_ROOT"])
prefix = (Path(os.environ["TMPDIR"])/"prefix.txt").read_text()
files = "crc eight format header manifest layout slot heads work".split()
program = prefix + "\n".join(Path(f+".lsrk").read_text() for f in files)
tests = gzip.decompress((root/"oracle/vectors.gz").read_bytes()).decode()
Path("all.lsrk").write_text(program+"\n"+tests)
sp.run([os.environ["LASER"],"build","all.lsrk","--dev","--lean","--target=wasm32",
        "--wasm-ld-arg","-zstack-size=1048576","-o","all.wasm"],check=True)
sp.run(["node",root/"../oracle/wasm.js","all.wasm"],check=True)
