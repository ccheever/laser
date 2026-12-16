import json, os, platform, re, subprocess as sp, sys
from pathlib import Path
from native import build, join, compare
from sweep import corpus, wasm
env=os.environ
work=Path(env["TMPDIR"])
game=Path(env.get("RUST_TREE","."))/"game"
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
from meta import small
from harvest import classified,extras
from builds import harvest,stress as build_stress
def test(src):
    file=work/"suite.lsrk"
    file.write_text(src)
    proc=sp.run([laser,"test",file,"--json","--pilot-fuel","200000000"],capture_output=True,text=True)
    if proc.stderr: print(proc.stderr,file=sys.stderr)
    obj=json.loads(proc.stdout)
    assert len(obj["entries"])==1 and Path(obj["entries"][0]["path"]).resolve()==file.resolve() and obj["entries"][0]["status"]=="complete",obj
    assert obj["arms"]==["native-o3","native-asan-ubsan","pilot"] and not obj["fuel_exhausted"],obj
    assert bool(proc.returncode)==(not obj["ok"]),obj
    return obj
def mutants(suite):
    checked=[]
    small_src=join(work,False)+small()
    # Use the fixed replay first. Only a real named test failure counts,
    # never a compiler error, missing executable or timeout.
    wasm(small_src)
    def refused(source):
        try:
            wasm(source)
        except sp.CalledProcessError as error:
            assert error.cmd[0]=="node" and "Error: laser_test_" in error.stderr,error
            print(next(line for line in error.stderr.splitlines() if "Error: laser_test_" in line))
            return True
        return test(source)["failed"]>0
    for label,before,after in [
        ("first track","for j in 0..<i:\n\t\t\t\tlet prev=paths[j]","for j in 1..<i:\n\t\t\t\tlet prev=paths[j]"),
        ("tracks","ends[i]>latest","ends[i]<latest"),
        ("membership","i<tracked","i>tracked"),
        ("list","a.section>section","a.section<section"),
        ("assets","split=i+1","split=i"),
        ("metadata","hint_count>1","hint_count>2"),
        ("development","debug or enabled","debug and enabled"),
        ("bake","value!=expected","value==expected"),
        ("layout","tag=tags[j]+1","tag=tags[j]+2"),
        ("field action","op=3","op=2"),
        ("codec","if e.kind==2: at=e.at+4","if e.kind==2: at=e.at+3"),
        ("evolution","if not gd_skip(edit r:, src:, nodes: old, root: at): return r","if field==GD_NONE or not gd_skip(edit r:, src:, nodes: old, root: at): return r")]:
        src=suite if label=="codec" else small_src
        if label=="evolution":
            module=work/"shapes.lsrk"
            old=module.read_text()
            assert before in old
            module.write_text(old.replace(before,after))
            try: bad=refused(suite)
            finally: module.write_text(old)
        else:
            assert src.count(before)==1,(label,src.count(before))
            bad=refused(src.replace(before,after))
        assert bad,label
        checked.append(label)
        print("refused",label,flush=True)
    return checked

def snapshots():
    from hashlib import sha256
    latest=max((p for p in Path("../../base/snapshot").iterdir() if p.name.isdigit()),key=lambda p:int(p.name))
    found={}
    for vendor in sorted(Path("vendor/base").rglob("*")):
        if not vendor.is_file(): continue
        published=latest/vendor.relative_to("vendor/base")
        assert published.read_bytes()==vendor.read_bytes(),(vendor,published)
        print(vendor,"matches",published,flush=True)
        found[str(vendor)]=dict(snapshot=latest.name,sha256=sha256(vendor.read_bytes()).hexdigest())
    assert found
    return found

def main():
    base=snapshots()
    if "replay" not in sys.argv:
        for name in ("types","digest","shared/records","shared/shapes","shared/values"):
            assert Path("vendor",name.split("/")[-1]+".lsrk").read_bytes()==Path("../data",name+".lsrk").read_bytes()
        run("python3","oracle/stock.py")
        vec={"tracks":tracks(),"classified":classified(game),"builds":harvest()}
        extras(game)
        for name in ("refusals","declarations"):
            vec[name]=(work/f"{name}.txt").read_text()
        for name,text in vec.items():
            assert text==Path(f"oracle/{name}.txt").read_text(),name
        print("Rust observations reproduced",flush=True)
    suite=join(work)+corpus()+small()
    result=test(suite)
    assert result["ok"],result
    owned={p.name:set(re.findall(r"(?m)^pub fn (test_\w+)",p.read_text())) for p in Path("oracle").glob("own_*.lsrk")}
    passed={t["name"] for t in result["entries"][0]["tests"] if t["status"]=="passed"}
    assert owned and all(names and names<=passed for names in owned.values()),(owned,passed)
    print("ownership",sorted(set.union(*owned.values())),flush=True)
    print("three arms",result["passed"],flush=True)
    from sweep_key import verify as verify_sweeps
    sampled=verify_sweeps()
    if "replay" in sys.argv: return
    verify=build()
    verify["residual"]=verify["lean_total"]-verify["lean_approved"]
    print(str(verify)[:600],flush=True)
    stress=compare()
    from overflow import overflow
    overflow_cases=overflow()
    build_inputs=build_stress()
    print("overflow",overflow_cases,flush=True)
    wasm_count=wasm(suite)
    refused=mutants(suite)
    version=run(laser,"--version").strip()
    assert env["K_PIN"] in version
    from adapter.overlay import integration
    counts=integration()
    from adapter.probe import probe
    counts["stock_consumer"]=probe()
    from adapter.boundaries import boundaries,large
    counts["boundaries"]=boundaries()
    counts["components"]=large()
    from adapter.controls import controls
    counts["sensitivity"]=controls()
    print(counts["sensitivity"],flush=True)
    records=Path("oracle/records.txt").read_text().splitlines()
    evidence=dict(base=base,compiler=version,exact3=env["EXACT3_PIN"],rustc=run("rustc","--version").strip(),host=platform.platform(),
        rung1={"command":"laser build derive.lsrk --lean --release --emit-abi abi --static-lib libgdr.a --json","lean":verify},
        rung2={"commands":["cargo build --release --locked --offline -p exact-game-asset","python3 oracle/check.py","laser test suite.lsrk --json --pilot-fuel 200000000","laser build arm.lsrk --lean --release --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o arm.wasm","node oracle/wasm.mjs arm.wasm laser_test_"],"arms":result["arms"],"tests":result["passed"],"vectors":{k:len(v.splitlines()) for k,v in vec.items()},"record_vectors":{k:sum(line.startswith(k+" ") for line in records) for k in "SVPE"},"stress":stress,"identity_migrations":stress,"overflow_cases":overflow_cases,"generated_per_package_digest_bake":build_inputs,"wasm":wasm_count,"mutants_refused":refused,"sampled_mutations":sampled},
        rung3={"commands":["cargo test --offline --locked -p exact-game-"+p for p in ("derive","asset")],"adapter":"oracle/adapter/overlay.py","counts":counts})
    (work/"main-evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
if __name__=="__main__": main()
