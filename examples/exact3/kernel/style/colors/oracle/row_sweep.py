"""Replay one row implementation in the exact provider closure of the lane."""
from pathlib import Path
import os, sys, json, subprocess, re
import run as replay
root=Path(os.environ["KS_STYLE_DIR"])
sys.path.insert(0,str(root/"oracle"))
from focus import focus
from test_report import complete
replay.root=root

def stripped(path):
    return re.sub('^from .* import .*$', '', path.read_text(), flags=re.M)

def assemble(unit,full=False):
    body=replay.code()
    original=stripped(root/"colors"/(unit+".lsrk"))
    assert body.count(original)==1
    tests=Path("oracle/"+unit+"_tests.lsrk").read_text()
    if full:
        tests=replay.tests(True)
    else:
        body=focus(body,original,tests)
    return body.replace(original,stripped(Path(unit+".lsrk")))+"\n"+tests

if __name__=="__main__":
    trial=Path(os.environ["KMUTATE_ROOT"])/"trial.lsrk"
    trial.write_text(assemble(sys.argv[1],"--full" in sys.argv))
    r=subprocess.run([os.environ["LASER"],"test",trial,"--json"],text=True,capture_output=True)
    if r.returncode:
        print(r.stdout[:1800],r.stderr[:1000])
        sys.exit(1)
    complete(json.loads(r.stdout),[trial])
    print(json.loads(r.stdout)["passed"],"passed")
