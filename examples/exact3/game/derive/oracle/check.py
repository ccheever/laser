import json, os, platform, re, subprocess as sp, sys
from pathlib import Path
from native import build, join, compare
from sweep import corpus, wasm
env=os.environ
work=Path(env["TMPDIR"])
game=Path(env["RUST_TREE"])/"game"
laser=env["LASER"]
def run(*args, **kw):
    return sp.check_output(args, text=True, **kw)
def tracks():
    fixture=(game/"derive/src/tests/deadline.rs").read_text()
    cases=fixture.split("in [(",1)[1].split("] {{",1)[0]
    cases="("+re.sub(r"Tick\((\d+)\)",r"\1",cases)
    (work/"pairs.rs").write_text("["+cases+",(Some(0),Some(0),Some(0)),(Some(u64::MAX),Some(1),Some(u64::MAX)),(Some(4),None,None)]")
    rust=json.loads((work/"rustc.json").read_text())
    env["CARGO_PKG_NAME"]="gdr-oracle"
    run(*rust,"oracle/tracks.rs","-o",work/"tracks")
    return run(work/"tracks")
def replay(vec):
    tests=["pub fn test_tracks() -> bool:", "\tvar a: FixedArray[u64, 2]=fixed_new()",
           "\tif gdr_deadline(ends: a.as_slice().take(0), finite: b\"\").present!=0: return false",
           "\tif gdr_deadline(ends: a.as_slice(), finite: b\"\").present!=0: return false"]
    for i,line in enumerate(vec.splitlines()[1:]):
        a,b,x,y,t,p=map(int,line.split())
        tests.extend([f"\ta[0]={a}",f"\ta[1]={b}",f'\tlet r{i}=gdr_deadline(ends: a.as_slice(), finite: b"\\x0{x}\\x0{y}")',f"\tif r{i}.tick!={t} or r{i}.present!={p}: return false"])
    return "\n".join(tests+["\treturn true",""])
def joined():
    return "".join(Path(p+".lsrk").read_text() for p in ("types","list"))
def test(src):
    file=work/"suite.lsrk"
    file.write_text(src)
    proc=sp.run([laser,"test",file,"--json","--pilot-fuel","200000000"],capture_output=True,text=True)
    if proc.stderr: print(proc.stderr,file=sys.stderr)
    obj=json.loads(proc.stdout)
    assert all(e["status"]=="complete" for e in obj["entries"]),obj
    assert bool(proc.returncode)==(not obj["ok"]),obj
    return obj
def main():
    vecpath=Path("oracle/tracks.txt")
    if "replay" not in sys.argv:
        run("python3","oracle/stock.py")
        vec=tracks()
        if "record" in sys.argv: vecpath.write_text(vec)
        assert vec==vecpath.read_text()
    src=join(work)
    suite=src+corpus()+replay(vecpath.read_text())
    result=test(suite)
    assert result["ok"],result
    if "replay" in sys.argv: return
    verify=build()
    verify["residual"]=verify["lean_total"]-verify["lean_approved"]
    print(str(verify)[:600])
    stress=compare()
    wasm_count=wasm(suite)
    bad=test((joined()+replay(vecpath.read_text())).replace("ends[i]>latest","ends[i]<latest"))
    assert bad["failed"]>0
    broken=test(suite.replace("if e.kind==2: at=e.at+4","if e.kind==2: at=e.at+3"))
    assert broken["failed"]>0
    version=run(laser,"--version").strip()
    assert env["K_PIN"] in version
    evidence=dict(compiler=version,exact3=env["EXACT3_PIN"],rustc=run("rustc","--version").strip(),host=platform.platform(),
        rung1={"command":"laser build derive.lsrk --lean --release --emit-abi abi --static-lib libgdr.a --json","lean":verify},
        rung2={"command":"python3 oracle/stock.py && tracks && laser test suite.lsrk --json","tests":result["passed"],"vectors":len(vec.splitlines()),"records":sum(line.startswith("V ") for line in Path("oracle/records.txt").read_text().splitlines()),"stress":stress,"wasm":wasm_count,"mutants_refused":2})
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
if __name__=="__main__": main()
