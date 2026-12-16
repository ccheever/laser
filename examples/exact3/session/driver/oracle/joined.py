"""Run the lead's build from a private projection without publishing at root."""
import os
from pathlib import Path
import subprocess
import tempfile

root=Path.cwd().parent
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as temp:
    dest=Path(temp)/"session"
    dest.mkdir()
    for f in root.iterdir():
        if f.name not in ("joined.json","evidence.json","suite.json"):
            (dest/f.name).symlink_to(f)
    for f in root.parent.iterdir():
        if f!=root:
            (dest.parent/f.name).symlink_to(f)
    p=subprocess.run(["./check.sh","joined"],cwd=dest)
    if (dest/"joined.json").exists():
        Path("oracle/joined.json").write_bytes((dest/"joined.json").read_bytes())
    raise SystemExit(p.returncode)
