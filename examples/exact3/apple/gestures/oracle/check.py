import json, os, platform, shlex, shutil, subprocess, sys
from pathlib import Path

env=os.environ
root=Path.cwd()
rust=Path(env.get("RUST_TREE") or Path(env.get("LANE_ROOT","."))/"rust")
d=Path(env["TMPDIR"])
target=Path(env["CARGO_TARGET_DIR"])
laser=env["LASER"]
report=dict(host=platform.platform(),rust_pin=env["EXACT3_PIN"],compiler_pin=env["K_PIN"],commands=[])
def run(*args,cwd=root,**options):
    cmd=shlex.join(map(str,args)).replace(str(rust),'$RUST_TREE').replace(str(target),'$CARGO_TARGET_DIR').replace(laser,'$LASER').replace(sys.executable,'python3').replace(str(root),'.')
    print(cmd,flush=True)
    report["commands"].append(cmd)
    p=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,**options)
    if p.returncode: print(p.stdout[:2400],flush=True)
    p.check_returncode()
    return p.stdout

def stock():
    quick=target/"gesture-quick"
    log=run("cargo","build","--message-format=json","--offline","--locked","--target-dir",quick,"--config",'profile.dev.package."*".opt-level=0',"--config","profile.dev.package.exact-num.opt-level=0","-p","exact-motion",cwd=rust)
    deps=sorted({str(Path(p).parent) for l in log.splitlines() for p in json.loads(l).get("filenames",[]) if p.endswith(".rlib")})
    lib=(rust/"apple/src/lib.rs").read_text()
    header=lib[lib.index("/// Flat C-ABI projection of one"):lib.index("pub mod gestures;")+len("pub mod gestures;")]
    (d/"stock").mkdir(exist_ok=True)
    (d/"stock/main.rs").write_text("use core::ffi::c_void;\n"+header+"\n"+Path("oracle/vectors.rs").read_text())
    shutil.copyfile(rust/"apple/src/gestures.rs",d/"stock/gestures.rs")
    with (d/"stock/gestures.rs").open("a") as f: f.write("\n"+Path("oracle/probe.rs").read_text())
    main=d/"stock/main.rs"
    main.write_text(main.read_text().replace("fn main() {","fn main() { gestures::probe();"))
    run("rustc","--edition=2021","--cfg",'feature="gestures"',d/"stock/main.rs","--extern",f"exact_motion={quick}/debug/libexact_motion.rlib",*["-Ldependency="+p for p in deps],"-o",d/"harvest")
    vectors=run(d/"harvest")
    (d/"vectors.txt").write_text(vectors)
    if sys.argv[1:]==["record"]: Path("oracle/vectors.txt").write_text(vectors)
    assert vectors==Path("oracle/vectors.txt").read_text()
    return vectors

from test import joined,test,shared,module
from native import cargo
import hashlib,re,audit,mutations

from results import summary as native_summary,extra_suites,outcome

def build():
    shutil.copyfile("../types.lsrk",d/"types.lsrk")
    src=d/"gestures.lsrk"
    src.write_text(joined())
    report["shared"]={name:hashlib.sha256(module(name).encode()).hexdigest() for name in shared}
    report["base"]=audit.snapshots()
    report["audit"]=dict(gesture=audit.inspect(src.read_text()))
    v=json.loads(run(laser,"verify",src,"--lean","--json"))
    assert v["ok"] and v["lean_certify_ok"] and v["verification_mode"]=="lean4"
    report["rung1"]=dict(approved=v["lean_approved_sites"],residual=v["lean_total_sites"]-v["lean_approved_sites"],sha256=hashlib.sha256(src.read_bytes()).hexdigest())
    owner=json.loads(run(laser,"build",src,"--owner","AppleGestureStore","--release","--lean","--emit-abi",d,"--static-lib",d/"libgestures.a","--json"))
    report["rung1"]["owner"]=dict(name=owner["owner"],**owner["lean_ir"])
    run(sys.executable,"-B","oracle/motion.py",*sys.argv[1:])
    report["audit"]["motion"]=audit.inspect((d/"motion/motion.lsrk").read_text())
    if env.get("APPLE_LIBRARIES"):
        Path(env["APPLE_LIBRARIES"]).write_text(str(d/"libgestures.a")+"\n"+str(d/"motion/abi/libmotion.a")+"\n")

def replay():
    rows=stock()
    src=test(d/"traces.lsrk")
    report["audit"]["tests"]=audit.inspect(src.read_text())
    info=report["rung2"]=dict(vectors=len(rows.splitlines()),seed="0x69a41b2d")
    info["native"]=json.loads(run(laser,"test",src,"--native-timeout-ms","3600000","--json"))
    assert info["native"]["ok"] and info["native"]["arms"]==["native-o3","native-asan-ubsan","pilot"]
    native=info["native"]
    assert native["test_report_version"]==2 and not native["entry_errors"]
    entry,=native["entries"]
    assert Path(entry["path"]).resolve()==src.resolve() and entry["status"]=="complete"
    assert len(entry["tests"])==native["passed"]>0
    assert all(t["status"]=="passed" for t in entry["tests"])
    entry["path"]="$TMPDIR/"+src.name
    assert native["passed"]>=info["vectors"]
    meta=json.loads(run(laser,"build",src,"--release","--lean","--target=wasm32","-o",d/"replay.wasm","--json"))
    info["wasm32"]=json.loads(run("node","oracle/wasm.mjs",d/"replay.wasm"))
    info["wasm32"].update(bytes=meta["wasm_bytes"],approved=meta["lean_approved"],residual=meta["lean_total"]-meta["lean_approved"])
    assert info["wasm32"]["passed"]==info["native"]["passed"]
    from compare import compare
    info["adapted_rows"]=compare(run)

def negative():
    import entries
    report.setdefault("rung2",{})["skip_adapter"]=entries.audit(run)

def generated_cases():
    import generated
    compare=generated.compare_bytes(run)
    compare["seed"]="0x69a41b2d"
    assert compare["byte_values"]==256 and min(compare["registration"],compare["snapshot_split"])>=1000000
    report.setdefault("rung2",{})["generated"]=compare

def integrated():
    import dependent,suite
    group,consumer=dependent.run_cases(run)
    stage=report["rung3"]=dict(focused=native_summary(group),dependent=native_summary(consumer),full_suite=False)
    if sys.argv[1:]==["differential"]: return
    env=suite.setup()
    from results import failed_cases,stock_parity
    from native import common
    def collect(name,cmd,cwd=suite.tree,settings=env):
        if name!="stock-suite": report["commands"].append(shlex.join(cmd).replace(str(target),"$CARGO_TARGET_DIR"))
        p=subprocess.run(cmd,cwd=cwd,env=settings,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        log=p.stdout.replace(str(target),"$CARGO_TARGET_DIR").replace(str(rust),"$RUST_TREE")
        (d/(name+".log")).write_text(log)
        info=outcome(log,p.returncode)
        if name=="inputs":
            assert "gesture_reorder_sync_reads_only_through_visitor_never_casting_held ... ok" in log
            assert "session_snapshot_visit_reorders_syncs_empty_and_populated_scenes ... ok" in log
            if p.returncode:
                info['failed_tests']=failed_cases(log)
                assert log.count("error: test failed, to rerun")==1 and "--test source_contract" in log

        if "diagnostics" in info: print(info["diagnostics"],flush=True)
        return info,log
    info,log=collect("suite",cargo())
    stage.update(info)
    stage["full_suite"]=bool(not info["exit"] and info["combined"].get("passed",0)>5 and "image_snapshot_reorder_sync_cross_crate_abi_empty_and_populated ... ok" in log)
    if not stage["full_suite"]:
        # A compile error in images stops Cargo before session tests run.
        # Exercise the real image consumer and another complete dependent.
        for name,cmd in extra_suites():
            stage[name],_=collect(name,cmd)
        stock_env=dict(os.environ,RUSTFLAGS="--cfg exact_native",RUSTDOCFLAGS="--cfg exact_native")
        report["commands"].append("cd $RUST_TREE && RUSTFLAGS='--cfg exact_native' RUSTDOCFLAGS='--cfg exact_native' "+shlex.join(cargo(common/'stock-target')).replace(str(target),"$CARGO_TARGET_DIR"))
        stage["stock-suite"],stock_log=collect("stock-suite",cargo(common/'stock-target'),rust,stock_env)
        from contracts import stock_contracts
        report["commands"].append("python3 -B oracle/contracts.py")
        raw,code=stock_contracts()
        log=raw.replace(str(rust),"$RUST_TREE")
        (d/"stock-contract.log").write_text(log)
        stage["stock-contract"]=outcome(log,code)
        stage["stock-contract"]["failed_tests"]=failed_cases(log)
        stage["stock_parity"]=stock_parity(stage,(d/"suite.log").read_text(),stock_log)

def mutate():
    run(sys.executable,'-B','oracle/mutations.py')
    faults=report.setdefault("rung2",{})["mutations"]={}
    report["rung2"]["mutation_provenance"]=json.loads((d/"sweep.json").read_text())
    for name in mutations.names:
        rows=(d/(name+".tsv")).read_text().splitlines()
        faults[name]=rows
    assert all(len(rows)==mutations.sample_limit(name)+1 and all(row.split("\t")[5]=="refused" for row in rows[1:]) for name,rows in faults.items())

def main():
    assert sys.argv[1:] in ([],["build"],["bench"],["record"],["differential"])
    report["rustc"]=run("rustc","--version").strip()
    if sys.argv[1:]==["record"]:
        stock()
        return
    build()
    if sys.argv[1:]==["build"]: return
    if sys.argv[1:]==["bench"]:
        run_output=run(sys.executable,"-B","oracle/bench.py")
        print(run_output)
        return
    failures=[]
    for action in (replay,negative,generated_cases,integrated,mutate):
        try: action()
        except Exception as error:
            failures.append(action.__name__+" "+str(error).replace(str(d),"$TMPDIR").replace(str(root),".").replace(str(rust),"$RUST_TREE"))
            print(failures[-1],flush=True)
    report["failures"]=failures
    if failures: sys.exit(1)

if __name__=="__main__":
    try:
        main()
    finally:
        if not sys.argv[1:] or sys.argv[1:]==["differential"]:
            Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
