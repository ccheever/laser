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
    require(len(data.splitlines())==452, "application cases")
    cases = w/"all.cases"
    cases.write_text(data+(HERE/"fan_in.cases").read_text())
    info = compare(HERE/"fan_in.lsrk",HERE/"fan_in.lsrm",cases,"incoming")
    require((info["cases"],info["region_calls"])==(458,455), "coverage")
    require(before==fingerprint(), "compiler changed during replay")
    print(before,info["direct_leaf_blake3"],info["cases_blake3"])


if __name__=="__main__":
    with tempfile.TemporaryDirectory() as tmp:
        run(Path(sys.argv[1]).resolve(),Path(tmp))
