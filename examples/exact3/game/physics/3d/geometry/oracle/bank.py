"""Link the native table owner to the ABI in the group's scratch directory."""
import hashlib,json,os,re,shutil,sys
from pathlib import Path
sys.path.insert(0,"oracle")
from check import build,root,run,laser,evidence
from laser_tests import complete

src=root/"geometry"
def sources(work, source=src/"retained"):
    work.mkdir(parents=True,exist_ok=True)
    for name in ("shape_spans","mesh_view"):
        shutil.copyfile(root/"shared"/(name+".lsrk"),work/(name+".lsrk"))
    sizes=[]
    for name,path in [("hull","convex/hull.lsrk"),("mesh","mesh/normal.lsrk")]:
        text=(root/path).read_text()
        start=text.index("pub fn p3_"+name+"_words(")
        sizes.append(text[start:text.index("\n\n",start)])
    (work/"sizes.lsrk").write_text("\n".join(sizes)+"\n")
    shutil.copyfile(source/"directory.lsrk",work/"directory.lsrk")
    shutil.copyfile(src/"oracle/retained/check.lsrk",work/"check.lsrk")
    # This compiler accepts only record declarations in an owner's imports.
    # Keep the executable shared providers exactly once in the owner unit.
    body=[]
    for name in ("shape_spans","mesh_view","sizes","directory"):
        text=(work/(name+".lsrk")).read_text()
        if name=="directory":
            text=re.sub(r"(?m)^from .*\n","",text)
        else:
            text=text.replace("pub fn ","fn ")
        body.append(text)
    body.append((source/"bank.lsrk").read_text())
    (work/"p3bank.lsrk").write_text("\n".join(body))
    return {p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(work.glob("*.lsrk"))}

def compile_bank(work, source=src/"retained"):
    files=sources(work,source)
    report=run(laser,"build","p3bank.lsrk","--owner","P3ShapeBank","--release","--lean","--emit-abi","abi","--json",cwd=work)
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","abi/p3bank.c","-o","bank.o",cwd=work)
    run("ar","rcs","libbank.a","bank.o",cwd=work)
    return files,json.loads(report)

def link():
    # The standard observer and its fault build link the same library.
    tag=sys.argv[1] if len(sys.argv)>1 else "geometry"
    if not (root/tag/"join").is_file(): tag="geometry"
    work=build/"retained"
    files,report=compile_bank(work)
    shim='#[path="abi/'+tag+'.rs"] mod original;\npub use original::*;\n#[path="retained/abi/p3bank.rs"] pub mod bank;\n'
    (build/"bridge.rs").write_text(shim)
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=group_bridge","bridge.rs",
        "-L.","-Lretained","-lstatic=group","-lstatic=bank","-o","libgroup_bridge.rlib")
    evidence["retained"]=dict(files=files,lean_ir=report["lean_ir"],compiler=run(laser,"--version").strip())
    return report

def test():
    work=build/"retained"
    hashes=sources(work)
    tests=complete(json.loads(run(laser,"test","check.lsrk","--native-timeout-ms","3600000","--json",cwd=work)),"check.lsrk")
    evidence.update(files=hashes,tests=tests["passed"],arms=tests["arms"])
    for arch in ("native64","wasm32"):
        doc=json.loads(run(laser,"verify","check.lsrk","--target="+arch,"--lean","--json",cwd=work))
        assert doc["ok"] and doc["lean_certify_ok"]
        count=doc["lean_approved_sites"]
        evidence[arch]=dict(approved=count,residual=doc["lean_total_sites"]-count)
    print("directory",tests["passed"],evidence["native64"],evidence["wasm32"],flush=True)
    (src/"retained.json").write_text(json.dumps(evidence,indent=2)+"\n")
if __name__=="__main__": test()
