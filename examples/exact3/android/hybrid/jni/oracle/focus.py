"""Only the changed unit and its fixed oracle cases, including Wasm."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

group = Path(__file__).resolve().parents[1]
root = group.parent
tests = group/"oracle/focused"


def run(stems, fast=False):
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as d:
        paths = []
        for stem in stems:
            file = stem+".lsrk"
            src = (group/file).read_text()+"\n"+(tests/file).read_text()
            path = Path(d)/file
            path.write_text(src)
            paths.append(file)
            subprocess.run([os.environ["LASER"], "build", file, "--release", "--lean",
                            "--target=wasm32", "-o", "cases.wasm"], cwd=d, check=True)
            subprocess.run(["node",root/"oracle/group.js",stem,"all"],cwd=d,check=True,timeout=4)
        if not paths or fast:
            return
        out = subprocess.check_output([os.environ["LASER"],"test",*paths,"--json"],cwd=d)
        data = json.loads(out)
        assert data["ok"] and [e["path"] for e in data["entries"]]==paths
        assert all(e["status"]=="complete" and e["tests"] for e in data["entries"])
        print("Focused tests",paths,data["passed"],flush=True)


if __name__=="__main__":
    run(sys.argv[2:] or sorted(p.stem for p in tests.glob("*.lsrk")), sys.argv[1]=="fast")
