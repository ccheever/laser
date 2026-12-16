"""Run the published session join in scratch, adding resident once."""
import json
import os
from pathlib import Path
import sys
import tempfile

here = Path.cwd()
session = here.parent
sys.path.insert(0, str(session / "oracle"))
from combined import joined

groups = json.loads((session/"joined.json").read_text())["groups"]
if "resident" not in groups:
    groups.append("resident")
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
    for name in groups + ["types.lsrk", "shared", "oracle"]:
        (Path(tmp)/name).symlink_to(session/name)
    try:
        os.chdir(tmp)
        report = joined(groups)
    finally:
        os.chdir(here)
    Path("joined.json").write_text(json.dumps(report, indent=2)+"\n")
    assert report["ok"]
