"""Run against committed inputs without rebuilding Rust in each mutant."""
import os
from pathlib import Path
import subprocess
import tempfile

from source import implementation, tests

with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as work:
    suite, _ = tests(Path("oracle/vectors.tsv").read_text())
    Path(work, "test.lsrk").write_text(implementation() + suite)
    raise SystemExit(subprocess.call([os.environ["LASER"], "test", "test.lsrk"], cwd=work))
