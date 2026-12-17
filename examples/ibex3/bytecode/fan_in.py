"""@ref LLP 0046.044.009#composition-test — no timed or selected path."""
from pathlib import Path
import hashlib
import shutil
import subprocess
import sys
import tempfile

from alternatives import APPS, FLAGS
from caller_trials import compare
from live import HERE, LASER, engine, require


def full_graph(w):
    # Preserve both successor fields and leave the exception window
    # unread. The logical algorithm and the two outputs do not change.
    src = (HERE/"fan_in.lsrk").read_text()
    for a,b,count in [("&1","&3",3),("n-i>=2","n-i>=4",1),("i=i+2","i=i+4",1),
                      (">>1",">>2",3),("row<<1","row<<2",1)]:
        require(src.count(a)==count,a)
        src = src.replace(a,b)
    code = (HERE/"fan_in.lsrm").read_text()
    for a,b in [("w4 / 2","w4 / 4"),("tbnz w4, #0, done","tbnz w4, #0, done\n    tbnz w4, #1, done"),
                ("sub x5, x5, #2","sub x5, x5, #4"),("x1, x5, lsl #2","x1, x5, lsl #1")]:
        require(code.count(a)==1,a)
        code = code.replace(a,b)
    for index in ("x7","x8"):
        code = code.replace(f"x2, {index}, lsl #1",f"x2, {index}")
        code = code.replace(f"x3, {index}, lsl #2",f"x3, {index}, lsl #1")
    (w/"full.lsrk").write_text(src)
    (w/"full.lsrm").write_text(code)


def run(root, w):
    fingerprint = lambda: hashlib.sha256(LASER.read_bytes()).hexdigest()
    before = fingerprint()
    tools = engine(root)
    text = (root/"crates/ibex-aot/src/analyze.rs").read_text()
    require(hashlib.sha256(text.encode()).hexdigest() ==
            "2e7d2b5ec8bf17b2fa10ca927d1e8c85dc5f0eb2e1c99fe9df9c0678fdb7c2d4", "Ibex revision")
    start = text.index("pub(crate) fn op_normal_succs(")
    (w/"succ.rs").write_text(text[start:text.index("\n}", start)+2])
    for name in ("walk_graph.rs","fan_in.rs"):
        shutil.copy(HERE/name,w)
    cmd = [*FLAGS,"-Adead_code","-C","lto=fat","fan_in.rs",
           "-L",f"dependency={tools['ibex_aot'].parent}"]
    for lib in ("ibex_bc","ibex_aot"):
        cmd += ["--extern",f"{lib}={tools[lib]}"]
    subprocess.run(cmd,cwd=w,check=True)
    apps = []
    for name in APPS:
        apps.append(w/(name+".ibc"))
        subprocess.run([tools["ibex3c"],root/f"bench/apps/{name}.tsx","-o",apps[-1]],check=True)
    data = subprocess.check_output([w/"fan_in",*apps],text=True)
    lines = data.splitlines(keepends=True)
    require(len(lines)==904, "application cases")
    full_graph(w)
    for i,(src,fixtures) in enumerate([(HERE/"fan_in","fan_in"),(w/"full","fan_in_full")]):
        cases = w/(fixtures+".cases")
        cases.write_text("".join(lines[i::2])+(HERE/(fixtures+".cases")).read_text())
        info = compare(src.with_suffix(".lsrk"),src.with_suffix(".lsrm"),cases,"incoming")
        require((info["cases"],info["region_calls"])==[(458,455),(462,456)][i], "coverage")
        require(before==fingerprint(), "compiler changed during replay")
        print(before,info["direct_leaf_blake3"],info["cases_blake3"])


if __name__=="__main__":
    with tempfile.TemporaryDirectory() as tmp:
        run(Path(sys.argv[1]).resolve(),Path(tmp))
