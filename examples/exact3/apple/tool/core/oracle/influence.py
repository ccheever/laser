"""Independent entry inventory and stock-answer controls at the Rust test boundary."""
from pathlib import Path
import os,re,shutil,subprocess

def inventory():
    base=Path("oracle/adapter")
    core={n for p in base.glob("*.rs") for n in re.findall(r"\bk::(\w+)\s*\(",p.read_text())}
    loaded=Path("vendor/loader/oracle/adapter/loaded.rs").read_text()
    history=set(re.findall(r"\b(loader_\w+)\s*\(",loaded))
    assert core and history
    return {"edge":core,"copies":history}

def after(name,signature):
    # The generated wire types have no Rust equivalents. Substitute the
    # observable answer at the same caller, in a stock binary compiled from
    # the pin. Do this AFTER successful native execution. An ordinary trace
    # gate would accept this substitution.
    wrong="1" if "Result<i64," in signature else "!out_ret"
    corrupt=""
    if name.startswith(("at_core_","at_build_target_")):
        corrupt='    if std::env::var("CORE_CORRUPT").as_deref()==Ok("'+name+'") { return Ok('+wrong+'); }\n'
    return corrupt+'''
    if std::env::var("CORE_POISON").as_deref()==Ok("%s") {
        if let Some(stock)=std::env::var_os("CORE_REPLACE") {
            let status=std::process::Command::new(stock)
                .args(std::env::args_os().skip(1))
                .env_remove("CORE_TRACE").env_remove("CORE_POISON").env_remove("CORE_REPLACE")
                .status().unwrap();
            std::process::exit(status.code().unwrap_or(1));
        }
        return Err(LaserError::Fail(998));
    }
'''%name

def binary(it,label):
    log=(it.work/(label+".log")).read_text()
    return Path(re.findall(r"Running (?:unittests src/lib.rs|tests/\w+.rs) \(([^\n]+)\)",log)[-1])

def save(it,label):
    shutil.copy2(binary(it,label),it.work/("reference-"+label))

def refuses(it,exe,filters,name,stock):
    # The exact same rustc build switches one entry at a time between
    # the linked answer and the stock test result. The post-call fault
    # must affect the consumer, including in error/refusal cases.
    def challenge(substitute):
        path=it.work/"influence.calls"
        path.unlink(missing_ok=True)
        env=dict(os.environ,CORE_TRACE=str(path),CORE_POISON=name)
        if substitute: env["CORE_REPLACE"]=str(it.work/("reference-"+stock))
        p=subprocess.run([exe,"--test-threads=1",*filters],cwd=it.tree/it.tool,env=env,
            capture_output=True,text=True,timeout=90)
        out=p.stdout+p.stderr
        (it.work/(("stock-answer-" if substitute else "poison-")+name+".log")).write_text(out)
        assert name in path.read_text().splitlines(),name
        if substitute:
            assert p.returncode==0 and "test result: ok." in out and "0 failed" in out,(name,out[-500:])
        return p.returncode!=0 and "Fail(998)" in out
    if name.startswith(("at_core_","at_build_target_")):
        outcome=subprocess.run([exe,"--test-threads=1",*filters],cwd=it.tree/it.tool,
            env=dict(os.environ,CORE_CORRUPT=name),capture_output=True,text=True,timeout=90)
        (it.work/("corrupt-"+name+".log")).write_text(outcome.stdout+outcome.stderr)
        assert outcome.returncode and "FAILED" in outcome.stdout,(name,"discarded a successful K result")
    assert challenge(False),name
    assert not challenge(True),name

def clock(it,prefix):
    # Counted histories don't set their clock. Use the original Apple
    # engine/plan setup in an extra test target so that entry has a witness.
    source=(it.tree/it.tool/"tests/counted_loader.rs").read_text()
    a=source.index("    let plan = contract::compile(")
    b=source.index("    let mut copies",a)
    probe=source[:source.index("mod loader_oracle")]+source[source.index("struct Measure;"):source.index("const RETAINED")]
    probe+="#[test] fn clock_roundtrip() {\n"+source[a:b]+"""
    let engine=exact_apple_session::core_engine(&plan,2,Box::new(Measure),viewport).unwrap();
    let mut loader=Loaded::new(engine,Faults::default(),BODY_CEILING);
    for now in [0,42,u64::MAX] {
        loader.set_now(now);
        assert_eq!(loader.now(),now);
    }
}
"""
    p=it.tree/it.tool/"tests/core_clock.rs"
    assert not p.exists()
    try:
        p.write_text(probe)
        label=prefix+"-clock"
        row=it.suite(label,it.pkg,["--test","core_clock"])
        assert not row["exit"] and row["passed"]
        if prefix=="stock": save(it,label)
        return row
    finally:
        p.unlink()
