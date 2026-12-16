from pathlib import Path
import os,re,shutil,sys,hashlib
from check import root,work,tool,tree,run,laser,evidence

sys.path.insert(0,str(root.parent/"oracle"))
sys.path.insert(0,str(root.parent/"haptics/oracle"))
def archive():
    os.chdir(root.parent)
    try:
        from combined import graph
        source,paths=graph(["controls","selection","haptics","admission"])
        os.chdir("haptics")
        from integrate import stamp
        extra=stamp()
        extra=re.sub(r'^fn ast_eq\b[^\n]*(?:\n\t[^\n]*)*','',extra,flags=re.M)
        source+="\n"+extra+"\n"+(root/"oracle/adapter/dependencies.lsrk").read_text()
    finally: os.chdir(root)
    shutil.copyfile("../types.lsrk",work/"types.lsrk")
    (work/"apple_join.lsrk").write_text(source)
    evidence["joined_sha256"]=hashlib.sha256(source.encode()).hexdigest()
    log,row=run("joined",[laser,"build","apple_join.lsrk","--release","--lean","--static-lib","libat.a","--emit-abi","joined_abi"],1)
    a,b=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    row.update(files=len(paths),approved=a,residual=b-a)
    print("joined",len(paths),a,b-a,flush=True)

if __name__=="__main__": archive()

def install():
    from suites import restore
    restore()
    (work/"joined").mkdir(exist_ok=True)
    abi=work/"joined_abi/apple_join.rs"
    for name in ["apple_tool","haptic"]:
        shutil.copyfile(abi,work/("abi/"+name+".rs"))
    os.chdir(root.parent)
    try:
        from linked import install_selection
        install_selection(tool)
        shutil.copyfile("oracle/adapter/bridge.rs",tool/"src/at_bridge.rs")
        with (tool/"src/lib.rs").open("a") as f:
            f.write("\nmod at_bridge;\n")
        os.chdir("haptics")
        from integrate import install as install_haptics
        install_haptics(work,tree,Path(os.environ["RUST_TREE"]))
        os.chdir(root.parent)
        shutil.copyfile("oracle/adapter/build.rs",tool/"build.rs")
        selection=tool/"src/selection.rs"
        selection.write_text(selection.read_text().replace("mod at_views;","pub(crate) mod at_views;"))
    finally: os.chdir(root)
    source=tool/"src/admit.rs"
    orig=source.read_text()
    api=orig[orig.index("/// One structured"):orig.index("impl IosAdmissionRefusal")]
    tail=orig[orig.index("#[cfg(test)]"):]
    shutil.copyfile("oracle/adapter/guidance_parts.rs",work/"guidance_parts.rs")
    loans=Path("oracle/adapter/loans.rs").read_text()
    (work/"loans.rs").write_text(loans.replace("plan.read_code(plan.code(b.expr)).0","provider.code(plan,&b)"))
    source.write_text("use exact_plan::{NodesId, Plan};\nuse std::{collections::BTreeSet,path::Path};\n"+
                      api+Path("oracle/adapter/bridge.rs").read_text()+"\n"+tail)
    assert source.read_text().endswith(tail)
    for path in ["src/admit_tests.rs","tests/scene_admission.rs","tests/scene_admission/cases.rs",
                 "tests/scene_admission/colour.rs","tests/scene_admission/safe_area.rs"]:
        assert (tool/path).read_bytes()==(Path(os.environ["RUST_TREE"])/"apple/tool"/path).read_bytes()
