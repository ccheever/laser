"""Trace successful calls in the second Rust overlay and skip each in turn."""
import os, re, shutil, subprocess
from pathlib import Path

out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"
trace=out/"calls"

import faults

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
            names.update(re.findall(r"txn_k::(la_txn_\w+|la_lengths_\w+|la_tree_\w+|la_accepted_change|la_accepted_read|la_counter_change|la_table_read)\(",text))
    expected=set(Path(__file__).with_name("entries.txt").read_text().split())
    assert names==expected,names^expected
    source=(out/"txn.rs").read_text()
    assert names==faults.changes.keys(),names^faults.changes.keys()
    rollback=(package/"src/incremental/rollback.rs").read_text()
    review=(package/"src/incremental/revalidate.rs").read_text()
    source,guards=faults.inject_sites(source,rollback,review)
    for name in sorted(names):
        marker="    let st = unsafe { laser_"+name+"("
        assert source.count(marker)==1,name
        start=source.index(marker)
        end=source.index("LaserError::from_status(st)?;",start)+len("LaserError::from_status(st)?;")
        change=faults.hooks(name,guards)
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
            let mut path=dir.join(exe.file_name().unwrap());
            if args.contains("txn_runtime_observations") {{path.set_extension("private");}}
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
    baselines={}
    for name in expected:
        if name in missing: continue
        # Each invocation was observed with these arguments. Recheck the
        # intact binary before testing its early-return branch.
        sample=faults.samples_for(trace/name)[0]
        exe,cwd,*args=sample.read_text().splitlines()
        def run(skip):
            env=dict(os.environ)
            env.pop("TXN_TRACE",None)
            if skip: env["TXN_SKIP"]=name
            return subprocess.run([exe,*args],env=env,cwd=cwd,capture_output=True,timeout=90)
        key=sample.read_bytes()
        if key not in baselines: baselines[key]=run(False)
        normal=baselines[key]
        assert normal.returncode==0,(name,exe,normal.stderr[-300:],normal.stdout[-300:])
        fault=run(True)
        assert fault.returncode!=0 and ("skipped "+name).encode() in fault.stdout+fault.stderr,(name,exe,fault.returncode)
        refused.append(name)
    print("refused",len(refused),"adapter skips",flush=True)
    assert not missing,missing
    results,bypasses=faults.probe(trace)
    return dict(fault="return ContractViolation before the generated K call",refused=refused,
                changed_successful_results=faults.changes,substitution_outcomes=results,
                rejected_bypasses=bypasses,
                alternate_results=faults.alternatives,changed_writes=faults.writes)

def extra(work,env):
    from workspace import mirror
    import profiles
    fixture="".join(Path(__file__).with_name(name).read_text() for name in ("extra.rs","mixed.rs"))
    command=["cargo","test","--offline","--locked","-p","exact-layout","--lib",
             "txn_runtime_observations","--","--nocapture"]
    stress=[*command[:-3],"txn_journal_differential","--","--nocapture"]
    def observe(tree,environment):
        module=tree/"layout/api/src/incremental/rollback.rs"
        original=module.read_bytes()
        try:
            module.write_bytes(original+fixture.encode())
            p=subprocess.run(command,cwd=tree,env=environment,capture_output=True,text=True)
            if p.returncode:
                print(p.stderr[-1600:],p.stdout[-1000:])
                p.check_returncode()
            # Keep the original skip/substitution witnesses separate.
            clean=environment.copy()
            clean.pop("TXN_TRACE",None)
            generated=subprocess.run(stress,cwd=tree,env=clean,capture_output=True,text=True)
            if generated.returncode:
                print(generated.stderr[-1600:],generated.stdout[-1800:])
                generated.check_returncode()
            return ([line for line in p.stdout.splitlines() if line.startswith("TXN ")],
                    [line for line in generated.stdout.splitlines() if line.startswith("TXN mix ")])
        finally:
            module.write_bytes(original)
    stock=dict(os.environ,CARGO_TARGET_DIR=str(out/"stock-extra"))
    stock.pop("CCC_OVERRIDE_OPTIONS",None)
    reference=mirror("txn_original")
    rows,expected_polls=observe(reference,stock)
    (out/"extra.txt").write_text("\n".join(rows)+"\n")
    actual,polls=observe(work,profiles.settings(env,True))
    assert expected_polls and polls==expected_polls,(expected_polls,polls)
    (out/"mixed.txt").write_text("\n".join(polls)+"\n")
    rounds=len({row.split()[2] for row in polls})
    print("matched",rounds,"mixed journal rounds and",len(polls),"polls",flush=True)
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
    assert failures and errors(work,profiles.settings(env,True))==failures
    for name in ("extra.txt","refusals.txt"):
        assert (out/name).read_bytes()==Path(__file__).with_name(name).read_bytes(),name
    return dict(command=" ".join(command),rows=len(rows),overflow=profiles.compare(reference,stock,work,env),
                journal=dict(command=" ".join(stress),rounds=rounds,polls=len(polls)),errors=" ".join(example),panics=len(failures.splitlines()))
