import os
from pathlib import Path
import subprocess

s = Path(os.environ["LANE_ROOT"]) / "scratch"
src = (s / "collection.lsrk").read_text()
seeds = [
    ("v==CA_SIGN: return", "v==CA_SIGN and false: return"),
    ("if r.pos!=r.end: return ca_fail", "if false: return ca_fail"),
    ("if text and not ca_utf8(raw)", "if false"),
    ("if scale>=0:\n\t\tif n!=1", "if scale>0:\n\t\tif n!=1"),
    ("if initial==48", "if initial==49"),
    ("0x6a09e667", "0x6a09e666"),
    ("number==0", "number==3"),
    ("return d.local", "return not d.local"),
    ("h[p]<h[selected]", "h[p]>h[selected]"),
    ("v<=r.written", "v<r.written"),
]
for i, (old, new) in enumerate(seeds):
    if i<3:
        paths="types lib wire records remedy ports_tests"
    elif i<5:
        paths="types number number_tests"
    elif i==5:
        paths="lib digest"
    else:
        paths="types lib evolution evolution_tests"
    src="\n".join(Path(x+".lsrk").read_text() for x in paths.split())
    assert src.count(old) == 1, old
    path = s / "mutant.lsrk"
    path.write_text(src.replace(old,new))
    r = subprocess.run([os.environ["LASER"], "test", path], capture_output=True,text=True)
    log = r.stdout + r.stderr
    (s / f"mutation{i}.log").write_text(log)
    assert r.returncode and "test_ca_" in log and "FAIL" in log, log[:500]
print(len(seeds), "mutants killed")
