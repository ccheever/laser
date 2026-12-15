import os, json, platform, subprocess, re, shutil, sys
from pathlib import Path
d = Path(os.environ["TMPDIR"])
rust = Path(os.environ["RUST_TREE"])
laser = os.environ["LASER"]
tree = d/"tree"
results = dict(rust="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f", compiler="dc92ac9bdf9c69cb80b57c2959c232341494323a",host=platform.platform(),commands=[])
def run(*args, cwd=None, reject=False):
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    label=" ".join(map(str,args)).replace(laser,"laser").replace(str(d),"$TMPDIR")
    results["commands"].append([label,p.returncode])
    if bool(p.returncode)!=reject:
        print(p.stdout[-3000:])
        raise RuntimeError(label)
    print(label,p.returncode,flush=True)
    return p.stdout

svg=tree/"host/svg-file"
os.environ["CARGO_TARGET_DIR"]=str(d/"cargo")
def cargo(*args):
    return run("cargo","test","--offline","--locked","-p","exact-svg-file",*args,cwd=tree)
if not tree.exists():
    shutil.copytree(rust,tree,symlinks=True)
from parts import joined,collect,make_cases
from integrate import adapt
shutil.rmtree(svg)
shutil.copytree(rust/"host/svg-file",svg)
(svg/"src/lib.rs").touch()
(svg/"tests").mkdir(exist_ok=True)
harvest=svg/"tests/harvest.rs"
harvest.write_text(collect((svg/"src/lib.rs").read_text(),(svg/"src/xml.rs").read_text()))
log=cargo("--test","harvest","--","--nocapture","--test-threads=1")
harvest.unlink()
counts,cases=make_cases(log)
results["vectors"]=counts
code=joined()
file=d/"svg.lsrk"
file.write_text(code)
build=json.loads(run(laser,"build",file,"--release","--lean","--emit-abi",d,"--static-lib",d/"libsvg.a","--json"))
results["rung1"]={"approved":build["lean_approved"],"residual":build["lean_total"]-build["lean_approved"]}
def check(source, reject=False):
    file=d/"cases.lsrk"
    file.write_text(source+cases)
    r=json.loads(run(laser,"test",file,"--json",reject=reject))
    assert r["failed"]>0 if reject else r["ok"] and r["passed"]>=sum(counts.values())
    return r
results["rung2"]=check(code)
run(laser,"build",d/"cases.lsrk","--release","--lean","--target=wasm32","-o",d/"svg.wasm")
results["wasm"]=int(run("node","oracle/wasm.js",d/"svg.wasm"))
seeds=[("parent<550","parent<=550"),("italic","plain"),("bits)/100.0","bits)/10.0"),("k<192","k<3"),("x=x*16+c","x=x*10+c"),("score+=256","score+=128"),("picks[as_u32(found)]=i","picks[as_u32(found)]=0"),("left-=cost","left-=0"),("j-=10","j-=9"),("left-=lengths[i]","left-=0"),("return 16\n\tq.open","return 15\n\tq.open"),("cost>q.left","cost>=q.left"),("x<=983039","x<983039"),("return 38","return 39"),("factor=inch/mm","factor=inch/cm"),("h=w/(x/y)","h=w*(x/y)"),('b"<svg:svg"','b"<svg:none"'),("s[p]==47","s[p]==48"),("n=4096","n=4097")]
for a,b in seeds:
    assert a in code
    check(code.replace(a,b),True)
results["mutations"]=len(seeds)
adapt(svg,d)
log=cargo("-p","contract-lower")
results["integration"]=list(map(int,re.findall(r"test result: ok. (\d+) passed",log)))
assert sum(results["integration"])>30
Path("evidence.json").write_text(json.dumps(results,indent=2)+"\n")
