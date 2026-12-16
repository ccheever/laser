"""Restore the original recorder paths in scratch, preserving its driver digests."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

source=Path.cwd()
with tempfile.TemporaryDirectory(dir=os.environ["AT_WORK"]) as temp:
    root=Path(temp)/"apple/tool"
    suite=root/"navigation"
    shutil.copytree(source,suite)
    (suite/"inputs.csv").rename(suite/"coverage.csv")
    for name in ("forms","oracle","devices","selection","vendor","types.lsrk","shared"):
        (root/name).symlink_to(source.parent/name)
    result=subprocess.call([suite/"run.sh",*sys.argv[1:]],cwd=suite)
    if not result and not sys.argv[1:]:
        shutil.copyfile(suite/"evidence.json",Path(os.environ["AT_WORK"])/"navigation-fresh.json")
    raise SystemExit(result)
