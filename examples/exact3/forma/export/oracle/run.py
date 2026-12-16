"""Run the export gate against an immutable checkout and publish in scratch."""
from pathlib import Path
import json
import os
import hashlib
import re
import shutil
import subprocess
import sys
import check as c
import faults
import standalone
import csv

assert sys.argv[1:] in ([],["bench"],["harvest"],["differential"])
c.report["vendors"]=standalone.vendors()
assert c.report["compiler_pin"]==os.environ['K_PIN']
assert c.report["rustc"].split()[1]==os.environ["RUSTUP_TOOLCHAIN"]

group = Path("export")
local = group / "oracle"
c.work = c.target_dir / "forma-export"
c.work.mkdir(exist_ok=True, parents=True)
c.stage = c.report["rung2"]
mirror = c.work / "source"
if mirror.exists():
    shutil.rmtree(mirror)
shutil.copytree(Path.cwd(), mirror, ignore=shutil.ignore_patterns("__pycache__"))
# Freeze adapters along with the K sources so all gates use one revision.
checkout=Path.cwd()
out=c.work
def publish(filename):
    assert c.report["compiler_pin"]==c.compiler_pin() and c.report["tool_sha256"]==c.tools()
    record=json.dumps(c.report,indent=2).replace(str(checkout),"$FORMA_ROOT")
    c.write(out/filename,record+"\n")
    print("Wrote",out/filename,flush=True)

os.chdir(mirror)
c.root=mirror
c.oracle=mirror/"oracle"
for path, digest in c.identity["source_sha256"].items():
    assert hashlib.sha256((c.rust / path).read_bytes()).hexdigest() == digest, path
ledger=list(csv.DictReader((group/"coverage.csv").open()))
for row in ledger:
    assert int(row["rust_lines"])==(c.rust/row["rust_path"]).read_bytes().count(b"\n"),row
assert all(row["status"]=="replayed" for row in ledger if row["kind"]=="test")
# Never reuse an earlier stock workspace after the reference changes.
stock=c.target_dir/"forma-group-export/stock"
if stock.exists(): shutil.rmtree(stock)
c.run(sys.executable, "oracle/group.py", "export", "harvest", cwd=mirror)
vectors = local / "export.txt"
if sys.argv[1:]==["harvest"]:
    print("Harvested",vectors.resolve())
    sys.exit(0)
assert vectors.read_bytes()==(checkout/vectors).read_bytes(),"committed vectors differ from Rust"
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
    publish("baseline.json")
    sys.exit(0)
c.stage = c.report["rung2"]
c.stage["recorded_independent_audit"]=json.loads(c.run(sys.executable,"export/oracle/sweep.py","export","recorded",cwd=mirror))
import stress
stress.run(local)
path = c.work / "replay.lsrk"
c.write(path, src)
r = json.loads(c.run(c.laser, "test", path, "--json"))
assert r["ok"] and r["arms"] == c.arms and not r["fuel_exhausted"]
assert not r["entry_errors"] and [e["status"] for e in r["entries"]]==["complete"]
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
c.report["inputs"]={str(p):hashlib.sha256(p.read_bytes()).hexdigest()
    for p in sorted(group.rglob("*")) if p.is_file() and
    (p.suffix in (".lsrk",".rs",".py",".tsv",".txt") or p.name in {"PROVIDERS","check.sh","mutation-inputs.json","HARVEST","mutation-fuel","audit-closure","coverage.csv"})}
c.report["scope"]="Export subgroup, substitutions in rung3.bypassed"
if sys.argv[1:]!=["differential"]:
    import integrate
    integrate.run()

publish("differential.json" if sys.argv[1:]==["differential"] else "evidence.json")
print("Export",c.report["rung2"]["vectors"],"vectors",r["passed"],"tests",len(c.report["rung2"]["refused"]),"faults")
