"""Exercise the exact Grid and Limits binding against the pinned example."""
import os
import re
import subprocess
from pathlib import Path

base=Path(os.environ['RUST_TREE'])/'game/kinematic'
bench=(base/'examples/kinematic_bench.rs').read_text()
def run(*args):
    subprocess.run(args,check=True)

src=Path('oracle/adapter/patch.py').read_text()
start=src.index("run(os.environ['LASER'],'check','bench_constants.lsrk')")
end=src.index("(target/'examples/kinematic_bench.rs').write_text")
exec(src[start:end])
