"""Build the exact graph consumed by the Metal lead, in scratch."""
import os
from pathlib import Path
import re
import shutil
import sys

def integrate(work,root,run):
    own=Path.cwd()
    sys.path.insert(0,str(own.parent/"oracle"))
    import join
    import integration
    tree=work/"gpu"
    os.environ["GM_WORK"]=str(work)
    os.chdir(own.parent)
    def cargo(tree,*args):
        return ["cargo","test","--offline","--locked","--manifest-path",tree/"Cargo.toml",
                "-p","exact-gpu-metal",*args]
    try:
        if tree.exists():
            shutil.rmtree(tree)
        shutil.copytree(root.parent,tree,ignore=shutil.ignore_patterns(".git","target"))
        graph=join.joined(work,run,False)
        integration.overlay(tree,["joined"])
        for p in ["src/pacing_tests.rs","src/pacing_fault_tests.rs","src/oldest_tests.rs","tests/pacing.rs"]:
            assert (root/p).read_bytes()==(tree/"metal"/p).read_bytes()
        result=dict(joined=graph)
        for name in ("metal","painter"):
            print("Testing",name,flush=True)
            out=run(["cargo","test","--offline","--locked","--manifest-path",tree/"Cargo.toml",
                     "-p","exact-gpu-"+name,"--no-fail-fast"],name+".log")
            result[name]=integration.counts(out)
            if name=="metal":
                cases={}
                for suite in ["pacing_tests","pacing_fault_tests","oldest_tests"]:
                    expected=re.findall(r"#\[test\]\s+fn (\w+)\(",(root/"src"/(suite+".rs")).read_text())
                    assert expected and all(f"test {suite}::{n} ... ok" in out for n in expected)
                    cases[suite]=expected
                assert "host layer lifecycle: passed" in out
                result["unmodified_tests"]=cases
            else:
                assert "real_metal_memory_with_glyphs_blur_and_two_active_slots_stays_within_12_mib ... ok" in out
            print(name,result[name],flush=True)
        print("Running the window suite",flush=True)
        out=run(cargo(tree,"--test","pacing","--","--ignored"),"window.log",allow_unseen=True)
        if "NOT RUN here:" in out:
            result["window"]=out.split("NOT RUN here:")[1].splitlines()[0]
        else:
            assert "pacing: 0 failures" in out
            result["window"]=[s for s in out.splitlines() if s.startswith(("pacing ","pacing:","power:","host layer"))]
        return result
    finally:
        os.chdir(own)
