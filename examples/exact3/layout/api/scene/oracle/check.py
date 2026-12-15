import json
import os
from pathlib import Path
import platform
import sys

here = Path.cwd()
sys.path.insert(1,str(here.parent/"oracle"))
from run import LASER, RUST, SOURCES, build, join, run, rust, verify
from groups import production, names

out = Path(os.environ["TMPDIR"]).resolve() if Path(os.environ["TMPDIR"]).name=="scene" else Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"scene"
os.environ["TMPDIR"] = str(out)
pin = Path(os.environ["KPORT"])/"compiler-pin" if "KPORT" in os.environ else here.parent/"oracle/compiler-pin"
e = dict(exact3="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
         laser=pin.read_text().strip(), host=platform.platform())
paths = [*SOURCES, "lists/space.lsrk", *production("graph"), *production("scene")]
names(paths)
prod = join(paths[len(SOURCES):])
os.chdir(here)
src = out/"scene.lsrk"
src.write_text(prod)
for target in ("native64","wasm32"):
    e.setdefault("rung1",{})[target] = verify(src,target)
e["rung1"]["commands"]=["laser verify scene.lsrk --target={native64,wasm32} --lean --json"]
from compile import library
bindings=library(src,out,build,run,RUST)
if sys.argv[1:]==["build"]:
    sys.exit(0)
from integrate import integrate
if sys.argv[1:]==["adapter"]:
    integrate(out,bindings,True)
    sys.exit(0)
flags=rust()
if sys.argv[1:]==["bench"]:
    from bench import bench
    bench(out,bindings,run,RUST,flags)
    sys.exit(0)
trace=out/"trace.rs"
trace.write_text((RUST/"layout/api/tests/interim.rs").read_text().replace("#[test]","").replace("ConstraintSpace::root(","observe(")+Path("oracle/root.rs").read_text())
run("rustc",*flags,trace,"-o",out/"trace",cwd=RUST)
data=run(out/"trace",capture=True)
rows=sorted(line.split("ROOT ")[1] for line in data.splitlines() if "ROOT " in line)
tests=""
for i,row in enumerate(rows):
    a,x,b,y,env,p,u,q,v=row.split()
    tests+=f"""
pub fn test_la_scene_root_{i}() -> bool:
	let r=la_constraint_space_root(available: LaOffer(first: LaAvailable(tag: {a}, raw: {x}), second: LaAvailable(tag: {b}, raw: {y})), env: {env})
	let basis=r.percent_basis
	return r.env=={env} and basis.first.present=={p} and basis.first.raw=={u} and basis.second.present=={q} and basis.second.raw=={v}
"""
test = out/"replay.lsrk"
test.write_text(prod+tests)
report=json.loads(run(LASER,"test",test,"--json",capture=True))
print(report)
assert report["ok"] and not report["failed"] and len(report["arms"])==3
e["rung2"]=dict(commands=["cargo build --offline --locked --release -p exact-layout",
    "rustc trace.rs --extern exact_layout=<rlib> -o trace","./trace",
    "laser test replay.lsrk --json"],roots=rows,test=report)
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
