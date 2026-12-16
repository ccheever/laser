"""Check the in-progress reader without claiming integration for the group."""
from pathlib import Path
import json
import hashlib
import re
import shutil
import subprocess
import sys
import check as c
import faults

group = Path("export")
local = group / "oracle"
c.work = c.target_dir / "forma-export"
c.work.mkdir(exist_ok=True, parents=True)
c.stage = c.report["rung2"]
mirror = c.work / "source"
if mirror.exists():
    shutil.rmtree(mirror)
shutil.copytree(Path.cwd(), mirror, ignore=shutil.ignore_patterns("__pycache__"))
for path, digest in c.identity["source_sha256"].items():
    assert hashlib.sha256((c.rust / path).read_bytes()).hexdigest() == digest, path
c.run(sys.executable, "oracle/group.py", "export", "harvest", cwd=mirror)
vectors = local / "export.txt"
assert vectors.read_bytes() == (mirror / vectors).read_bytes()
src = subprocess.check_output([sys.executable, "oracle/group.py", "export", "probe-source"], cwd=mirror).decode()
body, rest = src.split("fn forma_export_probe(",1)
tests = "fn forma_export_probe(" + rest.split("pub fn main() -> u32:", 1)[0]
c.report["group"]="export"
c.stage = c.report["rung1"]
c.abi=c.work/"abi"
c.abi.mkdir(exist_ok=True)
c.build(body)
c.verify(c.work/"forma.lsrk","wasm32")
if sys.argv[1:]==["bench"]:
    import bench
    c.stage=c.report["bench"]={}
    bench.run(local)
    sys.exit(0)
c.stage = c.report["rung2"]
if (local/"mutation-audit.tsv").exists(): c.stage["recorded_independent_audit"]=json.loads(c.run(sys.executable,"oracle/group_audit.py","export","recorded",cwd=mirror))
path = c.work / "replay.lsrk"
c.write(path, src)
r = json.loads(c.run(c.laser, "test", path, "--json"))
assert r["ok"] and r["arms"] == c.arms and not r["fuel_exhausted"]
assert r["passed"] == len(re.findall(r"^pub fn test_", tests, re.M)) > 0
c.stage.update(passed=r["passed"], arms=r["arms"], refused=[], vectors=len(vectors.read_text().splitlines()),
               sha256=hashlib.sha256(src.encode()).hexdigest())
faults.run(c, mirror / group, body, tests, r["passed"])
dest = c.work / "replay.wasm"
c.stage = c.report["wasm32"]
b = json.loads(c.run(c.laser,"build",path,"--release","--lean","--target=wasm32",
                     "--wasm-ld-arg","-zstack-size=1048576","-o",dest,"--json"))
assert b["ok"] and b["verification_mode"] == "lean4"
actual = json.loads(c.run("node",c.oracle/"wasm.mjs",dest))
assert len(actual)==r["passed"]
c.stage.update(approved=b["lean_approved"],residual=b["lean_total"]-b["lean_approved"],tests=actual)
assert c.report["compiler_pin"]==c.compiler_pin() and c.report["tool_sha256"]==c.tools()
for p in list(group.glob("*.lsrk")) + list(local.glob("*.rs")) + list(local.glob("*.lsrk")) + [vectors]:
    assert p.read_bytes()==(mirror/p).read_bytes(),p
c.report["scope"]="Export subgroup, substitutions in rung3.bypassed"
if sys.argv[1:]!=["differential"]:
    import integrate
    integrate.run()

c.write((c.work if sys.argv[1:]==["differential"] else group)/"evidence.json",json.dumps(c.report,indent=2)+"\n")
print("Export",c.report["rung2"]["vectors"],"vectors",r["passed"],"tests",len(c.report["rung2"]["refused"]),"faults")
