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
shutil.copytree(rust/"host/svg-file",svg,dirs_exist_ok=True)
(svg/"tests").mkdir(exist_ok=True)
harvest=svg/"tests/harvest.rs"
lib=(svg/"src/lib.rs").read_text()
sniff=lib[lib.index("fn sniffing_reads"):lib.index("fn the_header_gives")]
harvest.write_text(Path("oracle/harvest.rs").read_text()+"\n#[test]\n"+sniff.rsplit("#[test]",1)[0])
log=cargo("--test","harvest","--","--nocapture","--test-threads=1")
harvest.unlink()
vectors=re.findall(r"VECTOR (.*)",log)
assert len(vectors)>=40
Path("oracle/vectors.txt").write_text("\n".join(vectors)+"\n")
results["vectors"]=len(vectors)
code="\n".join(Path(p).read_text() for p in ["vendor/base/text.lsrk","text.lsrk","lib.lsrk"])
cases=[]
for i,row in enumerate(vectors):
    val,raw=row.split(":")
    data="".join("\\x%02x"%b for b in bytes.fromhex(raw))
    cases.append(f'@export_abi\npub fn test_svg_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn svg_sniff(b"{data}")=={val}\n')
file=d/"svg.lsrk"
file.write_text(code)
build=json.loads(run(laser,"build",file,"--release","--lean","--emit-abi",d,"--json"))
results["rung1"]={"approved":build["lean_approved"],"residual":build["lean_total"]-build["lean_approved"]}
def check(source, reject=False):
    file=d/"cases.lsrk"
    file.write_text(source+"\n".join(cases))
    r=json.loads(run(laser,"test",file,"--json",reject=reject))
    assert r["failed"]>0 if reject else r["ok"] and r["passed"]>=len(vectors)
    return r
results["rung2"]=check(code)
seeds=[('b"<svg:svg"','b"<svg:none"'),("s[p]==47","s[p]==48"),("n=4096","n=4097")]
for a,b in seeds:
    assert a in code
    check(code.replace(a,b),True)
results["mutations"]=len(seeds)
Path("evidence.json").write_text(json.dumps(results,indent=2)+"\n")
