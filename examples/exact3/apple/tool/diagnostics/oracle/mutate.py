"""Run kmutate on a private copy. Keep scratch and the compiler cache out of the checkout."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

if sys.argv[1:] == ["trial"]:
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        body = "\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
        tests = (Path(os.environ["TMPDIR"])/"assertions.txt").read_text()
        path = Path(tmp)/"survey.lsrk"
        path.write_text(body+"\n"+tests)
        sys.exit(subprocess.call([os.environ["LASER"], "test", str(path)]))
for file in Path("order").read_text().splitlines():
    if file.startswith("vendor/"):
        continue
    output = Path(os.environ["TMPDIR"])/(file+".tsv")
    command = 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py trial'
    status = subprocess.call(["kmutate",file,"--root",".","--run",command,"--out",str(output),"--jobs","1","--seed","1","--max","1000"])
    if status: sys.exit(status)
