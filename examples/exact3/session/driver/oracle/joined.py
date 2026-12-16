"""Run the lead's build from a private projection without publishing at root."""
import os
from pathlib import Path
import subprocess
import tempfile

from projection import project
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as temp:
    dest=project(Path(temp))
    p=subprocess.run(["./check.sh","joined"],cwd=dest)
    if (dest/"joined.json").exists():
        Path("oracle/joined.json").write_bytes((dest/"joined.json").read_bytes())
    raise SystemExit(p.returncode)
