"""Run from lead/ with build products isolated in TMPDIR."""
from pathlib import Path
import json
import os
import platform
import re
import shutil
import sys

ROOT = Path.cwd()
sys.path.insert(0, str(ROOT.parent / "oracle"))
import check as c

work = c.WORK
compiler = c.run([c.LASER, "--version"]).strip()
pin = re.search("git=([0-9a-f]{40})", compiler)[1]
assert pin == os.environ["K_PIN"]
report = dict(compiler=pin, exact3=os.environ["EXACT3_PIN"], host=platform.platform(),
              rustc=c.run(["rustc", "--version"]).strip(), commands=c.LOG)
vectors = (ROOT / "oracle/vectors.txt").read_text()
assert c.harvest() == vectors
shutil.copyfile(ROOT.parent / "types.lsrk", work / "types.lsrk")
shutil.copyfile(ROOT / "traits.lsrk", work / "traits.lsrk")
report["traits"] = c.replay("".join(l for l in vectors.splitlines(True) if l.startswith("T ")))
(ROOT / "evidence.json").write_text(json.dumps(report,indent=2)+"\n")
