"""Replay all frozen cases against one wasm32 mutant in isolated scratch."""
from pathlib import Path
import tempfile
import os
import run as audit
from render import replay

with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as d:
    audit.dest = Path(d)
    suite = replay()
    (audit.dest/"fault.lsrk").write_text(audit.stage()+suite)
    audit.run(audit.laser, "build", "fault.lsrk", "--target=wasm32", "--release",
              "--lean", "-o", "fault.wasm")
    assert int(audit.run("node", Path("oracle/wasm.js").resolve(), "fault.wasm", timeout=5).stdout) == suite.count("pub fn test_")
