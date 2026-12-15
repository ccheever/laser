import os, json, platform, subprocess, re, shutil, sys
from pathlib import Path
d = Path(os.environ["TMPDIR"])
rust = Path(os.environ["RUST_TREE"])
laser = os.environ["LASER"]
tree = d/"tree"
window = tree/"host/windows"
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

def cargo(*args):
    return run("cargo","test","--offline","--locked","-p","exact-windows",*args,cwd=tree)

if not tree.exists():
    shutil.copytree(rust,tree,symlinks=True)
shutil.copytree(rust/"host/windows",window,dirs_exist_ok=True)
source=(window/"tests/window.rs").read_text()
harvest = window/"tests/harvest.rs"
harvest.write_text(Path("oracle/harvest.rs").read_text()+source.replace("{dispatch, ","{"))
log=cargo("--test","harvest","--","--nocapture","--test-threads=1")
harvest.unlink()
vectors=re.findall(r"VECTOR (.*)",log)
assert len(vectors)>=50
Path("oracle/vectors.txt").write_text("\n".join(vectors)+"\n")
results["vectors"]=len(vectors)
def tests():
    for i,vector in enumerate(vectors):
        args=", ".join(k+": "+v for k,v in zip("event a b w h stale visible shows result_code x y".split(),vector.split(),strict=True))
        yield f"@export_abi\npub fn test_win_{i}() -> bool:\n\treturn win_case({args})\n"
code=Path("dispatch.lsrk").read_text()
replay=Path("oracle/replay.lsrk").read_text()+"\n".join(tests())
def check(source, reject=False):
    file=d/"cases.lsrk"
    file.write_text(source+replay)
    r=json.loads(run(laser,"test",file,"--json",reject=reject))
    assert r["failed"]>0 if reject else r["ok"] and r["passed"]>=len(vectors)
    return r
results["rung2"]=check(code)
build=json.loads(run(laser,"build","dispatch.lsrk","--release","--lean","--emit-abi",d,"--json"))
results["rung1"]={"approved":build["lean_approved"],"residual":build["lean_total"]-build["lean_approved"]}
seeds=[("return 11","return 10"),("flags&2","flags&4"),("return 12","return 10"),("return 18","return 10"),("a!=0","a==0"),("i32_to_f64(value)","i32_to_f64(0)")]
for a,b in seeds:
    assert a in code
    check(code.replace(a,b),True)
results["mutations"]=len(seeds)
Path("evidence.json").write_text(json.dumps(results,indent=2)+"\n")
