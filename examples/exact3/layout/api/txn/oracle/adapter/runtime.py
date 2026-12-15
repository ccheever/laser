"""Trace successful calls in the second Rust overlay and skip each in turn."""
import os, re, shutil, subprocess
from pathlib import Path

out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"
trace=out/"calls"

# These faults preserve Ok, every out-parameter and the real trace.
# Each must affect a stock-checked observation or fail the invocation.
changes={
    "la_txn_skip_new":"!out_ret",
    "la_txn_changed":"!out_ret",
    "la_txn_calc_px":"out_ret ^ (1u64<<62)",
    "la_txn_find_calc":"u32::MAX",
    "la_txn_review_begin":"0",
    "la_txn_review_answer":"0",
    "la_txn_review_node":"0",
    "la_txn_patch_request":"255",
    "la_txn_changed_range":"!out_ret",
}

# Only the second integration uses these hooks. The first uses unmodified
# generated bindings. A skip returns before entering K. A witness is emitted
# after the real FFI call, once per function in each test executable.
def instrument(work):
    if trace.exists(): shutil.rmtree(trace)
    trace.mkdir()
    package=work/"layout/api"
    names=set()
    for directory in ("src","examples"):
        for p in (package/directory).rglob("*.rs"):
            text=p.read_text()
            ignored=re.findall(r"let\s+_\s*=\s*txn_k::(la_txn_\w+)\(",text)
            assert not ignored,(p.name,"discarded K result",ignored)
            names.update(re.findall(r"txn_k::(la_txn_\w+|la_lengths_\w+|la_tree_project_admission)\(",text))
    expected=set(Path(__file__).with_name("entries.txt").read_text().split())
    assert names==expected,names^expected
    source=(out/"txn.rs").read_text()
    for name in sorted(names):
        marker="    let st = unsafe { laser_"+name+"("
        assert source.count(marker)==1,name
        start=source.index(marker)
        end=source.index("LaserError::from_status(st)?;",start)+len("LaserError::from_status(st)?;")
        change=""
        if name in changes:
            change=f"""
    if std::env::var("TXN_CHANGE").as_deref()==Ok("{name}") {{
        eprintln!("changed {name}");
        out_ret={changes[name]};
    }}
"""
        source=source[:start]+f"""
    if std::env::var("TXN_SKIP").as_deref()==Ok("{name}") {{
        eprintln!("skipped {name}");
        return Err(LaserError::ContractViolation);
    }}
"""+source[start:end]+f"""
    static ONCE: std::sync::Once=std::sync::Once::new();
    ONCE.call_once(|| {{
        if let Some(root)=std::env::var_os("TXN_TRACE") {{
            let dir=std::path::PathBuf::from(root).join("{name}");
            std::fs::create_dir_all(&dir).unwrap();
            let exe=std::env::current_exe().unwrap();
            let args=std::env::args().skip(1).collect::<Vec<_>>().join("\\n");
            let path=dir.join(exe.file_name().unwrap());
            std::fs::write(path,format!("{{}}\\n{{}}\\n{{}}",exe.display(),
                std::env::current_dir().unwrap().display(),args)).unwrap();
        }}
    }});
"""+change+source[end:]
    (out/"traced.rs").write_text(source)
    (out/"entries.txt").write_text("\n".join(sorted(names))+"\n")

def probe():
    expected=(out/"entries.txt").read_text().splitlines()
    missing=[name for name in expected if not (trace/name).is_dir()]
    print("unreached adapter entries",missing,flush=True)
    refused=[]
    for name in expected:
        if name in missing: continue
        # Each invocation was observed with these arguments. Recheck the
        # intact binary before testing its early-return branch.
        sample=sorted((trace/name).iterdir())[0]
        exe,cwd,*args=sample.read_text().splitlines()
        def run(skip):
            env=dict(os.environ)
            env.pop("TXN_TRACE",None)
            if skip: env["TXN_SKIP"]=name
            return subprocess.run([exe,*args],env=env,cwd=cwd,capture_output=True,timeout=90)
        normal=run(False)
        assert normal.returncode==0,(name,exe,normal.stderr[-300:],normal.stdout[-300:])
        fault=run(True)
        assert fault.returncode!=0 and ("skipped "+name).encode() in fault.stdout+fault.stderr,(name,exe,fault.returncode)
        refused.append(name)
    print("refused",len(refused),"adapter skips",flush=True)
    assert not missing,missing
    # Replay the exact private executable, including its arguments. Its
    # expected stdout was independently harvested from stock Rust.
    sample=next(p for p in (trace/"la_txn_skip_new").iterdir()
                if "txn_runtime_observations" in p.read_text())
    exe,cwd,*args=sample.read_text().splitlines()
    expected=Path(__file__).with_name("extra.txt").read_bytes().splitlines()
    def observations(name):
        env=dict(os.environ,TXN_CHANGE=name)
        env.pop("TXN_TRACE",None)
        trial=subprocess.run([exe,*args],env=env,cwd=cwd,capture_output=True,timeout=30)
        if name: assert ("changed "+name).encode() in trial.stderr,name
        rows=[line for line in trial.stdout.splitlines() if line.startswith(b"TXN ")]
        return trial.returncode==0 and rows==expected
    assert observations(""),"intact private executable"
    for name in changes:
        assert not observations(name),("discarded successful K answer",name)
    print("refused",len(changes),"successful result substitutions",flush=True)
    return dict(fault="return ContractViolation before the generated K call",refused=refused,
                changed_successful_results=changes)

def extra(work,env):
    from workspace import mirror
    fixture=Path(__file__).with_name("extra.rs").read_text()
    command=["cargo","test","--offline","--locked","-p","exact-layout","--lib",
             "txn_runtime_observations","--","--nocapture"]
    def observe(tree,environment):
        module=tree/"layout/api/src/incremental/rollback.rs"
        original=module.read_bytes()
        try:
            module.write_bytes(original+fixture.encode())
            p=subprocess.run(command,cwd=tree,env=environment,capture_output=True,text=True)
            if p.returncode:
                print(p.stderr[-1600:],p.stdout[-1000:])
                p.check_returncode()
            return [line for line in p.stdout.splitlines() if line.startswith("TXN ")]
        finally:
            module.write_bytes(original)
    stock=dict(os.environ,CARGO_TARGET_DIR=str(out/"stock-extra"))
    stock.pop("CCC_OVERRIDE_OPTIONS",None)
    reference=mirror("txn_original")
    rows=observe(reference,stock)
    (out/"extra.txt").write_text("\n".join(rows)+"\n")
    actual=observe(work,env)
    assert rows and actual==rows,(rows,actual)
    example=["cargo","run","--offline","--locked","-p","exact-layout","--example","txn_errors"]
    def errors(tree,environment):
        # This binary deliberately catches panics. The unmodified suites
        # and the private observations supply the fail-fast witnesses.
        environment=environment.copy()
        environment.pop("TXN_TRACE",None)
        path=tree/"layout/api/examples/txn_errors.rs"
        path.write_bytes(Path(__file__).with_name("refusals.rs").read_bytes())
        try:
            return subprocess.check_output(example,cwd=tree,env=environment,text=True)
        finally:
            path.unlink()
    failures=errors(reference,stock)
    (out/"refusals.txt").write_text(failures)
    assert failures and errors(work,env)==failures
    for name in ("extra.txt","refusals.txt"):
        assert (out/name).read_bytes()==Path(__file__).with_name(name).read_bytes(),name
    return dict(command=" ".join(command),rows=len(rows),errors=" ".join(example),panics=len(failures.splitlines()))
