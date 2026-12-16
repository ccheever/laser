"""Build the portable program and native sessions without a Rust checkout."""
from pathlib import Path
import sys,os,subprocess,runpy,json,re,hashlib
folder=Path(__file__).resolve().parent
sys.path.insert(0,str(folder.parents[1]/"oracle"))
from groups import here, fragment, members
from assemble import scratch

def vendor():
    published=here.parents[1]/"base/snapshot"
    # The parent group runner copies only text/engine into its scratch tree.
    snapshot=json.loads((folder/"base.json").read_text())
    if published.is_dir():
        latest=max(p for p in published.iterdir() if p.is_dir() and p.name.isdigit())
    else:
        latest=None
    label=latest.name if latest else snapshot["snapshot"]
    for path in sorted((here/"vendor/base").rglob("*.lsrk")):
        relative=Path(*path.relative_to(here/"vendor/base").parts[1:])
        if latest:
            assert (latest/relative).read_bytes()==path.read_bytes(),str(path)
        else:
            assert hashlib.sha256(path.read_bytes()).hexdigest()==snapshot["sha256"][str(relative)]
        print("base",relative,label,flush=True)
    return label

def main():
    vendor()
    plan=runpy.run_path(str(folder/"stage.py"))
    source="\n".join(fragment(here/p) for p in plan["support"])+"\n"
    source+="\n".join(fragment(p) for p in members("bidi"))+"\n"
    (scratch/"engine.lsrk").write_text(source)
    def run(*args):
        print(*args,flush=True)
        return subprocess.check_output([os.environ["LASER"],*args],cwd=scratch,text=True)
    for target,out in [("native64",["--emit-abi","native"]),("wasm32",["-o","engine.wasm"])]:
        v=json.loads(run("verify","engine.lsrk","--target="+target,"--lean","--json"))
        assert v["ok"] and v["lean_certify_ok"] and not v["counterexamples"]
        run("build","engine.lsrk","--target="+target,"--lean","--release",*out)
    private=re.sub(r"^@export_abi\n","",source,flags=re.M).replace("pub fn ","fn ")
    for name,owner,file in [("direction","TeDirectionOwner","owner"),("css","TeCssOwner","css_owner")]:
        path=scratch/("te_"+name+".lsrk")
        path.write_text(private+"\n"+(folder.parent/(file+".lsrk")).read_text())
        run("build",path.name,"--owner",owner,"--lean","--release","--emit-abi",name,"--static-lib","lib"+name+".a")

if __name__=="__main__": main()
