"""Check the group in isolation, then use the lead's archive for Cargo."""
import json
from hashlib import sha256
import focus
import csv
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path

import spec

work = Path(os.environ["TMPDIR"]).resolve()
laser = os.environ["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else "check"
mac = platform.system()=="Darwin"
commands = []
providers = [Path("../shared.lsrk"),Path("../shared/rows.lsrk"),Path("../shared/gm_visitors.lsrk"),Path("../shared/arena_ops.lsrk")]
modules = list(map(Path,Path("join.txt").read_text().splitlines()))
files = [*providers,*modules,Path("link.lsrk")]

def run(args, log, *, expected_failure=False, window=False,inspect_status=False, probe=False, **kwargs):
    p = subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,**kwargs)
    (work/log).write_text(p.stdout)
    name = " ".join(map(str,args)).replace(str(work),"$TMPDIR").replace(laser,"$LASER").replace(str(work.parent),"$CARGO_TARGET_DIR")
    commands.append(dict(command=name,exit=p.returncode))
    if probe:
        commands[-1]["perturb"]=kwargs["env"]["GM_FAULT"]
        commands[-1]["restore"]=kwargs["env"]["GM_SKIP"]
        assert p.returncode in (0,101),p.stdout[-1000:]
        return p.stdout
    if window or inspect_status:
        return p.returncode,p.stdout
    if bool(p.returncode)!=expected_failure:
        print(p.stdout[-4000:],file=sys.stderr)
        sys.exit(f"{name} exited {p.returncode}")
    return p.stdout

def generate():
    expr = (Path("oracle/vectors").read_text()+Path("oracle/limits").read_text()).splitlines()
    pieces = [p.read_text() for p in sorted(Path("oracle").glob("*replay.lsrk"))]
    lines = "\n".join(pieces).splitlines()
    rows = sorted(lines,key=lambda line:not line.startswith("from "))
    for i in range(0,len(expr),10):
        rows += [f"pub fn test_gm_pacing_{i}() -> bool:", "\tfacets fuel"]
        rows += [f"\tif not ({e}): return false" for e in expr[i:i+10]]
        rows.append("\treturn true")
    (work/"cases.lsrk").write_text("\n".join(rows)+"\n")
    return len(expr)

def test(path=None,negative=False):
    path=path or work/"cases.lsrk"
    code,raw=run([laser,"test",path,"--json"],"fault.log" if negative else "replay.log",inspect_status=True)
    data=json.loads(raw)
    assert set(data["arms"])=={"pilot","native-o3","native-asan-ubsan"}
    assert len(data["entries"])==1 and data["entries"][0]["status"]=="complete",data
    assert Path(data["entries"][0]["path"]).resolve()==path
    assert not data["fuel_exhausted"] and not data["entry_errors"]
    assert data["passed"]+data["failed"]>0
    if code:
        assert negative and not data["ok"] and data["failed"]>0,data
    else:
        assert data["ok"] and not data["failed"]
    return {k:data[k] for k in ("arms","passed","failed")}

def refresh(key_to_run):
    results={}
    for key,(module,_) in focus.suites.items():
        if key!=key_to_run: continue
        root,hashes,_=focus.stage(work,key)
        paths=[root/"cases.lsrk"]
        if key in ("slot","owner"): paths.insert(0,root/"fast.lsrk")
        for path in paths: test(path)
        file=root/(module+".lsrk")
        original=file.read_text()
        for before,after in spec.faults:
            if before not in original: continue
            name=before+" -> "+after
            assert original.count(before)==1 and name not in results,name
            try:
                file.write_text(original.replace(before,after))
                for path in paths:
                    result=test(path,True)
                    if result["failed"]:
                        results[name]=dict(module=module,stage=path.name,failed=result["failed"],
                                           mutant_sha256=sha256(file.read_bytes()).hexdigest(),**hashes)
                        break
                else:
                    raise AssertionError("surviving seeded mutation: "+name)
            finally:
                file.write_text(original)
    assert results
    return results

def mutations():
    from recorded import verify
    return verify(work, spec.faults, refresh if mode == "seed" else None)

def portable_tests(tests):
    wasm=work/"cases.wasm"
    code,built=run([laser,"build",work/"cases.lsrk","--target=wasm32","--release","--lean","-o",wasm],
                   "cases-wasm.log",inspect_status=True)
    if code:
        if not mac and not shutil.which("wasm-ld") and ("posix_spawn failed" in built or "wasm-ld" in built):
            print("Skipping wasm32 execution: wasm-ld unavailable",flush=True)
            return dict(status="not run",reason="wasm-ld unavailable",diagnostic=built[-500:].replace(str(work),"$TMPDIR"))
        sys.exit(built[-2000:])
    good,sites=map(int,re.search(r"LEAN (\d+)/(\d+)",built).groups())
    portable=json.loads(run(["node","oracle/replay.mjs",wasm,str(tests["passed"])],"wasm.log"))
    portable.update(approved=good,residual=sites-good,bytes=wasm.stat().st_size)
    return portable

def main():
    assert mode in ("check","verify","build","sweeps","faults","verify-seeds","seed","replay","record","harvest","bench","integrate","differential","audit")
    for p in files:
        shutil.copyfile(p,work/p.name)
    if mode=="replay":
        print(generate(),test(),flush=True)
        return
    output=run([laser,"build",work/"link.lsrk","--release","--lean","--emit-abi",work/"abi",
                "--static-lib",work/"libcandidate.a"],"build.log")
    approved,total=map(int,re.search(r"LEAN (\d+)/(\d+)",output).groups())
    assert all((work/"abi"/(p.stem+".rs")).exists() for p in files)
    pin=os.environ["K_PIN"]
    assert pin[:12] in (work/"abi/gm_pacing.rs").read_text().splitlines()[0]
    if mode=="build": return
    if mode=="sweeps":
        print(focus.verify(work))
        return
    if mode in ("faults","verify-seeds","seed"):
        print(len(mutations()),"seeded mutations refused",flush=True)
        return
    if mode=="bench":
        subprocess.run([sys.executable,"oracle/bench.py"],check=True)
        return
    if mode=="audit":
        print("pacing",generate(),test(),flush=True)
    root=Path(os.environ["RUST_TREE"]).resolve()/"gpu/metal"
    for row in csv.DictReader(Path("coverage.csv").read_text().splitlines()):
        assert int(row["rust_lines"])==len((root.parents[1]/row["rust_path"]).read_bytes().splitlines())
    if mode=="integrate":
        from live import integrate
        result=integrate(work,root,run)
        (work/"live.json").write_text(json.dumps(dict(rung3=result,commands=commands),indent=2))
        if result["window"]["status"]=="failed":
            sys.exit("Window suite failed. See live.json and window.log.")
        return
    (work/"original.rs").write_text(spec.source(root))
    (work/"thread.rs").write_text(spec.thread(root))
    sdk=(root/"src/ffi/link.rs").read_text()
    (work/"schedule.rs").write_text(sdk[sdk.index("fn schedule("):sdk.index("/// The pacing thread: it makes")])
    for path in Path("oracle").glob("*.rs"):
        shutil.copyfile(path,work/path.name)
    run(["rustc","--edition=2024","-O",*spec.flags,work/"reference.rs","-o",work/"reference"],"rustc.log")
    observed=run([work/"reference"],"observed")
    saved=Path("oracle/vectors")
    edges=spec.limits(work,run,"stock")
    if mode in ("record","harvest"):
        assert mac, "The resume seed requires an Apple host"
        saved.write_text(observed)
        Path("oracle/limits").write_text(edges)
    assert edges==Path("oracle/limits").read_text()
    expected=saved.read_text()
    if not mac:
        expected=spec.host_filter(expected)
    assert observed==expected,"Rust output differs from committed vectors"
    if mode=="harvest": return
    from guard import audit
    shutil.copyfile("oracle/adapter/quarantine.rs",work/"quarantine.rs")
    run(["rustc","--edition=2024","-O",*spec.flags,"--cfg","generated",work/"reference.rs",
         "-L",work,"-lstatic=candidate","-o",work/"generated"],"generated-build.log")
    generated=json.loads(run([work/"generated","generated",("1024" if mode=="audit" else "1000000")],"generated.log"))
    assert generated["cases"]>=(1024 if mode=="audit" else 1000000) and 0<generated["quarantined"]<generated["cases"]
    assert generated["splits"]==16
    assert generated["plans"]==generated["payloads"]==generated["cases"]
    print("Startup diagnostics",generated,flush=True)
    entries=audit(work,root,run,observed)
    print("Verified binding results and refused correct-answer bypass:",len(entries),flush=True)
    if mode=="audit":return
    n=generate()
    tests=test()
    print("pacing",n,tests,flush=True)
    sweeps=focus.verify(work)
    print("Verified sweep inputs",sweeps["samples"],flush=True)
    refused=mutations()
    print("Seeded K faults rejected",len(refused),flush=True)
    portable=portable_tests(tests)
    report=dict(host=[platform.system(),platform.machine()],compiler=os.environ["K_PIN"],
                exact3=os.environ["EXACT3_PIN"],rustc=run(["rustc","--version"],"version.log").strip(),
                commands=commands,rung1=dict(approved=approved,residual=total-approved),
                rung2=dict(sweeps=sweeps,generated=generated,wasm32=portable,bypass_rejected=entries,vectors={"pacing":n},refused=refused,seeded="verified",**tests))
    if not mac: report["rung2"]["skipped"]=["macOS ResumeKeepsGeneration and DeliverWhilePaused Rust seeds (K replayed)"]
    # Keep the verified differential results if a later OS test fails.
    # The final report still requires the unmodified integration run.
    (work/"differential.json").write_text(json.dumps(report,indent=2)+"\n")
    if mode in ("check","record","verify"):
        if mac:
            from live import integrate
            report["rung3"]=integrate(work,root,run)
        else:
            report["rung3"]="not run (Apple-only Metal)"
    dest=Path("evidence.json") if mode in ("check","record") else work/"differential.json"
    if mode=="verify": dest=work/"evidence.json"
    dest.write_text(json.dumps(report,indent=2)+"\n")
    if mac and mode in ("check","record","verify"):
        window=report["rung3"]["window"]
        if window["status"]=="failed" and not window.get("matches_stock"):
            sys.exit("Window suite failed. See evidence.json and window.log.")
if __name__=="__main__":
    main()
