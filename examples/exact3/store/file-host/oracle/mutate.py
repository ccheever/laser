"""Replay committed boundary and seeded cases in a kmutate working copy."""
import os
from pathlib import Path
from tempfile import TemporaryDirectory

# No reference or Cargo compilation needed. Isolate generated K for each copy.
with TemporaryDirectory() as temp:
    os.environ["CARGO_TARGET_DIR"] = temp
    os.environ.setdefault("RUST_TREE", temp)
    import run
    import replay

    rows = []
    for suite in ["oracle", "core/oracle"]:
        rows.extend(Path(suite,"vectors.txt").read_text().splitlines())
    run.replay(run.sources(), replay.tests(rows), "mutant")
    print(len(rows), "committed cases", run.evidence["rung2"]["arms"])
