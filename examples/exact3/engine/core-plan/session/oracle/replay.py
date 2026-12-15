"""Run against committed inputs without rebuilding Rust in each mutant."""
import os
import resource
from pathlib import Path
import subprocess
import tempfile

from source import implementation, tests

# Mutants can turn a halving loop into an unbounded allocation loop.
resource.setrlimit(resource.RLIMIT_CPU, (120, 125))
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as work:
    suite, _ = tests(Path("oracle/vectors.tsv").read_text())
    Path(work, "test.lsrk").write_text(implementation() + suite)
    raise SystemExit(subprocess.call([os.environ["LASER"], "test", "test.lsrk"], cwd=work))
