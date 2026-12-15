"""Small kmutate target. Never refresh the oracle inside a mutant."""
import os
import resource
from pathlib import Path
import subprocess
import tempfile

from trace import join, suite
from scalar import replay

# Mutants can turn a halving loop into an unbounded allocation loop.
resource.setrlimit(resource.RLIMIT_CPU, (4, 5))
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as work:
    tests, _ = suite(Path("oracle/vectors.tsv").read_text())
    scalars, _ = replay(Path("oracle/vectors.tsv").read_text())
    source = join() + scalars + tests + Path("oracle/private.lsrk").read_text()
    Path(work, "test.lsrk").write_text(source)
    result = subprocess.run([os.environ["LASER"], "test", "test.lsrk"], cwd=work)
    raise SystemExit(result.returncode)
