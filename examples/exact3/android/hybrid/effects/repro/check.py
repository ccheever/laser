"""Reproduce the two shared-bank limits without allocating either bank."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

folder = Path(__file__).resolve().parent
shared = folder.parents[1] / "shared"
with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as work:
    for name in ("pending.lsrk", "pending_api.lsrk", "packets.lsrk"):
        shutil.copyfile(shared/name, Path(work)/name)
    names = ["local_frames.lsrk", "http_packets.lsrk"]
    for name in names:
        shutil.copyfile(folder/name, Path(work)/name)
    args = [os.environ["LASER"], "test", *names, "--json"]
    report = json.loads(subprocess.check_output(args, cwd=work))
    assert report["ok"] and not report["entry_errors"]
    assert [r["path"] for r in report["entries"]] == names
    assert all(r["status"] == "complete" for r in report["entries"])
    assert report["passed"] == 2
    print(report["passed"], "limits reproduced on", *report["arms"])
