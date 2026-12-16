"""Use the lead's real bindings for the independent inline cases too."""
from pathlib import Path
import json
import sys
import os

root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root.parent/"oracle"))
from run import run, commands, compiler_pin, scratch, laser, integrated
from assemble import assemble
import groups, integrate, retire, scan, runtime_calls, workspace

def main():
    result={"compiler_pin":compiler_pin()}
    import csv
    with (root.parent/"GROUPS.tsv").open() as f:
        order=[r["group"] for r in csv.DictReader(f,delimiter="\t")]
    # The integration snapshot omits the itemize buffer from native.txt.
    # Supply the actual owner in this process only. Keep the lead's
    # independent inventory and duplicate checks enabled.
    members=groups.members
    def with_buffer(name,native=False):
        files=members(name,native)
        owner=root.parent/"itemize/buffer.lsrk"
        if name=="itemize" and native and owner.is_file() and owner not in files:
            files.append(owner)
            result["additional_owner"]="itemize/buffer.lsrk"
        return files
    groups.members=with_buffer
    try:
        result["joined"]=groups.build(run,order)
    finally:
        groups.members=members
    result["paragraph"]=groups.paragraph(run)
    result["retire"]=retire.build(run)
    result["scan"]=scan.build(run,assemble(windows=False))
    integrated()
    run(laser,"build","engine.lsrk","--release","--lean","--target=native64","--emit-abi","native")
    stock=workspace.prepare("stock")
    runtime_calls.instrument()
    integrate.link(run)
    for name in ("scan","paragraph"):
        run("rustc","--crate-type=rlib","--crate-name",name+"_k","--edition=2021","-O",
            "-L","native=.","-l","static="+name,name+"/"+name+".rs","-o","lib"+name+"_k.rlib")
    staged=integrate.stage("integrated")
    # Run every inline case separately so that the calling group is observable.
    result["cases"]={}
    import re
    names=re.findall(r"#\[test\]\s+fn (\w+)\(",(stock/"text/engine/tests/inline_edits.rs").read_text())
    assert len(names)==4
    for name in names:
        for path in (scratch/"called").iterdir(): path.unlink()
        for work in (stock,staged):
            env=dict(os.environ,**(integrate.flags_for(False) if work==staged else {}))
            log=run("cargo","test","--locked","--offline","-p","exact-text","--test","inline_edits",name,"--","--exact","--nocapture",env=env,cwd=work)
            assert "1 passed; 0 failed" in log
        calls=sorted(path.name for path in (scratch/"called").iterdir())
        assert calls
        if name.startswith("every_generated_inline_edit"):
            runtime_calls.verify({"te_edit_source_stage","te_edit_cache_place","te_edit_cache_commit"},set(calls))
        result["cases"][name]=calls
    result["commands"]=commands
    (scratch/"combined.json").write_text(json.dumps(result,indent=2)+"\n")
    print("combined",len(names),flush=True)

if __name__=="__main__":main()
