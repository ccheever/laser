"""Build the exact graph consumed by the Metal lead, in scratch."""
from hashlib import sha256
import os
import json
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
        graph["wasm32"]["execution"]=json.loads(run(["node","oracle/portable.mjs",
                work/"metal_joined.wasm"],"portable.log"))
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
        code,out=run(cargo(tree,"--test","pacing","--","--ignored"),"window.log",window=True)
        result["window"]=window_result(code,out)
        window=result["window"]
        window["binary"]=identity(run,out,True)
        if window["status"]=="failed" or os.environ.get("PACING_COMPARE_STOCK")=="1":
            # Compare only with a fresh run of the same unmodified instrument.
            raw=work/"stock"/"gpu"
            if raw.exists():
                shutil.rmtree(raw)
            shutil.copytree(root.parent,raw,ignore=shutil.ignore_patterns(".git","target"))
            # Cargo may reuse the first workspace's artifact for the same
            # package in a different source tree. Isolate their fingerprints.
            code,out=run(cargo(raw,"--target-dir",work/"stock-target","--test","pacing","--","--ignored"),
                         "window-stock.log",window=True)
            window["stock"]=window_result(code,out)
            window["stock"]["binary"]=identity(run,out,False)
            comparison=compare_cases(window["stock"]["output"],window["output"])
            complete=all(any(re.fullmatch(r"pacing: [1-9][0-9]* failures?",s) for s in log["output"])
                         for log in (window,window["stock"]))
            window["matches_stock"]=bool(complete and comparison["stock"] and comparison["stock"]==comparison["joined"])
            window["comparison"]=comparison
        else:
            window["comparison"]="stock control only runs on failure"
        print("Window",result["window"]["status"],result["window"]["comparison"],flush=True)
        return result
    finally:
        os.chdir(own)

def identity(run,out,joined):
    binary=Path(re.search(r"Running tests/pacing.rs \((.*?)\)",out)[1])
    symbols=run(["nm","-g",binary],"window-"+("joined" if joined else "stock")+"-nm.log")
    has_slot=" T _laser_gm_link_slot_profile" in symbols
    assert has_slot==joined,"unexpected pacing binary, check Cargo target isolation"
    return dict(sha256=sha256(binary.read_bytes()).hexdigest(),gm_link_slot_profile=has_slot)

def window_result(code,out):
    start=out.find("host layer lifecycle:")
    lines=out[start if start>=0 else 0:].split("error: test failed")[0].splitlines()
    status="failed"
    if "NOT RUN here:" in out and "exit status: 77" in out:
        status="unavailable"
    elif code==0 and "pacing: 0 failures" in lines and not any(s.startswith("FAIL ") for s in lines):
        status="passed"
    return dict(status=status,output=lines)

def compare_cases(stock,joined):
    # The thread count and cycle number vary. Compare the event names
    # and preserve all values in the complete instrument output.
    def failures(lines):
        names=set()
        for line in lines:
            if not line.startswith("FAIL "): continue
            name,_,detail=line[5:].partition(": ")
            if name in ("events","teardown"):
                name+=": "+detail.split(" cycle ")[0].split(": ")[0]
            names.add(name)
        return sorted(names)
    previous,current=failures(stock),failures(joined)
    return dict(stock=previous,joined=current,new=sorted(set(current)-set(previous)))
