import os, re, shutil
from pathlib import Path as P

pkg=P("engine/core-engine")
work=P(os.environ["TMPDIR"])
tree=work/"tree"
rust=P(os.environ["RUST_TREE"])
capture=work/"capture.tsv"
boundary=work/"boundary.txt"

def write(path, data):
    if not path.exists() or path.read_text()!=data:
        path.write_text(data)

def restore():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target",".lake"))
    for rel in (P("Cargo.lock"),pkg/"Cargo.toml",P("engine/core-link/tests/fixtures/body.expr")):
        write(tree/rel,(rust/rel).read_text())
    for name in ("lib.rs","journal.rs","state.rs","origin_hooks.rs","terminal_companion.rs","terminal_reload.rs"):
        rel=pkg/"src"/name
        write(tree/rel,(rust/rel).read_text())
    write(tree/pkg/"build.rs",(rust/pkg/"build.rs").read_text())

def fixtures():
    inputs=(rust/pkg/"src/origin_hooks_tests.rs").read_text()
    helper=inputs[inputs.index("struct Fixed;"):inputs.index("#[test]")]
    for key,source in zip(("COUNT","ACCOUNT","DRAFT"), re.findall('r#"(.*?)"#',inputs,re.S)):
        helper+=f'const {key}: &str = r#"{source}"#;\n'
    terminal=(rust/pkg/"src/terminal_companion.rs").read_text()
    helper+=terminal[terminal.index("    struct Cell;"):terminal.index("    #[test]")]
    fixtures=re.findall(r'let source = (".*?\n");',terminal,re.S)
    assert len(fixtures)==3
    for key,source in zip(("GRID","ABSOLUTE","LIST"),fixtures):
        helper+=f"const {key}: &str = {source};\n"
    tests=tree/pkg/"tests"
    write(tests/"fixtures.in",helper)
    write(tests/"origin_capture.rs",P("oracle/harvest.rs").read_text()+"\n"+P("oracle/boundary.rs").read_text())
    os.environ["ORIGIN_BOUNDARY"]=str(boundary)

def harvest(run):
    restore()
    fixtures()
    boundary.unlink(missing_ok=True)
    capture.unlink(missing_ok=True)
    os.environ["ORIGIN_CAPTURE"]=str(capture)
    from adapter.proof import native
    cmd=["cargo","test","--offline","--locked","-p","exact-core-engine","--features","development","--test","origin_capture","--","--test-threads=1"]
    results=run(*cmd,cwd=tree)
    assert all("test "+name+" ... ok" in results for name in ("turn_loans","terminal_without_data","published_action","harvest"))
    result=run("env",native,*cmd,"native_observation",cwd=tree)
    assert "test native_observation ... ok" in result
    return capture.read_text(), "test native_observation ... ok" in result

def bench(run):
    text=(rust/pkg/"src/origin_hooks.rs").read_text()
    start=text.index("    pub fn set_platform_dark(")
    write(work/"dark.in","impl Engine {\n"+text[start:text.index("\n    }",start)+6]+"\n}\n")
    shutil.copy("oracle/bench.rs",work)
    run("rustc","--edition=2021","-O","bench.rs","-L","abi","-lstatic=origin",cwd=work)
    code='import subprocess,resource,sys;subprocess.run(["./bench"],check=True);print("combined peak RSS",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,"bytes" if sys.platform=="darwin" else "KiB")'
    print(run("python3","-c",code,cwd=work),end="")

def integrated(run,stage,abi):
    from adapter.install import install
    stock=boundary.read_bytes()
    boundary.unlink()
    install(tree,abi)
    command=["cargo","test","--offline","--locked","-p","exact-core-engine","--features","development"]
    os.environ["ORIGIN_CAPTURE"]=str(capture)
    capture.unlink(missing_ok=True)
    results=run(*command,"--test","origin_capture","--","--test-threads=1",cwd=tree)
    assert all("test "+name+" ... ok" in results for name in ("turn_loans","terminal_without_data","published_action","harvest"))
    stage["turn_loans"]=True
    stage["terminal_without_data"]=True
    assert capture.read_text()==P("oracle/capture.tsv").read_text()
    assert stock==boundary.read_bytes()==P("oracle/boundary.txt").read_bytes()
    stage["boundary_lines"]=len(stock.splitlines())
    stage["adapter_vectors"]=len(capture.read_text().splitlines())
    assert (tree/pkg/"src/origin_hooks_tests.rs").read_bytes()==(rust/pkg/"src/origin_hooks_tests.rs").read_bytes()
    skipped(run,stage,abi)
    for name,args in [("engine_lib",["--lib"])]:
        output=run(*command,*args,cwd=tree)
        stage[name]=counts(output)
        print(name,stage[name],flush=True)
        stage["origin_cases"]=re.findall(r"test (origin_hooks::tests::\w+) \.\.\. ok",output)
        stage["terminal_cases"]=re.findall(r"test (terminal_companion::tests::\w+) \.\.\. ok",output)
        assert len(stage["origin_cases"])==(rust/pkg/"src/origin_hooks_tests.rs").read_text().count("#[test]")
        assert len(stage["terminal_cases"])==(rust/pkg/"src/terminal_companion.rs").read_text().count("#[test]")

def counts(output):
    rows=re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored",output)
    assert rows and sum(int(a) for a,b,c in rows)
    return dict(zip(["passed","failed","ignored"],[sum(map(int,col)) for col in zip(*rows)]))

def skipped(run,stage,abi):
    # Instrument a second, disposable build only. A bypass must change a
    # vector or invalidate an assertion in the underlying fixture.
    sources={}
    cases={
        "origin_hooks": {
            "clock_to":"Verdict::Ended","platform_dark":"false","set_platform_dark":"false",
            "apply_origin_writes":"Verdict::Ended","type_from_host":"Ok(None)",
            "deliver_recorded":"Err(Verdict::Consumed)","call_turns":"self.log.turns[..0].iter()",
            "test_identifiers":"None","restore_posted_events":"()","is_open":"false",
            "session":"0","now_ms":"0.","slot_by_name":"None","scrollable":"Vec::new()",
            "call_turn_heads":"self.log.turns[..0].iter()","record_external_delivery":"verdict",
            "take_posted_events":"Vec::new()","scene_generation":"0","restore_scene_generation":"()",
            "new_origin":'Err("skipped".into())',"new_with_accounts":'Err("skipped".into())',
            "act_by_name":'Err("skipped".into())',"account_seal":"None","admits_reply":"Ok(())",
        },
        "terminal_reload":{"refresh_terminal_sources":"Ok(true)","open_terminal_with_surface":'Err("skipped".into())',
                           "reload_terminal_plan":'Err("skipped".into())'},
        "terminal_companion":{"open_terminal":'Err("skipped".into())',
                              "take_revision_with_terminal":"Ok(None)","dispatch_terminal_key":"Ok(false)"}
    }
    try:
        for module,methods in cases.items():
            path=tree/pkg/"src"/(module+".rs")
            sources[path]=s=path.read_text()
            for name,value in methods.items():
                m=re.search(r"^    pub fn "+name+r"\b.*?\{",s,re.M|re.S)
                assert m,name
                s=s[:m.end()]+f'\n        if std::env::var("ORIGIN_SKIP").as_deref()==Ok("{name}") {{return {value};}}'+s[m.end():]
            write(path,s)
        from adapter import proof
        proof.trace_carry(run,stage,abi)
        names=proof.guard(sources,tree,pkg,rust,cases)
        cmd=["cargo","test","--offline","--locked","-p","exact-core-engine","--features","development","--test","origin_capture","--","--test-threads=1"]
        baseline=P("oracle/capture.tsv").read_text()
        capture.unlink(missing_ok=True)
        observed=run(*cmd,cwd=tree)
        for case in set(proof.loans)|set(proof.secondary):
            assert "test "+case+" ... ok" in observed
        assert capture.read_text()==baseline
        native=run("env",proof.native,*cmd,"native_observation",cwd=tree)
        assert "test native_observation ... ok" in native
        stage["native_observation"]=True
        stage["observed_loans"]=proof.loans
        stage["observed_secondary"]=proof.secondary
        proof.audit_faults(run,stage,tree,cmd)
        proof.original(run,stage,tree,cmd,names)
        for methods in cases.values():
            for name in methods:
                capture.unlink(missing_ok=True)
                os.environ["ORIGIN_SKIP"]=name
                try:
                    # These 30 controls specifically measure the harvest trace.
                    run(*cmd,"harvest",cwd=tree)
                except RuntimeError as err:
                    if "test harvest ... FAILED" not in str(err): raise
                else:
                    assert capture.read_text()!=baseline,name
                stage.setdefault("bypasses_refused",[]).append(name)
    finally:
        os.environ["CE_ORIGIN_ABI"]=str(abi)
        os.environ.pop("ORIGIN_SKIP",None)
        for path,body in sources.items(): write(path,body)

def strings(run,stage):
    plan=(rust/"plan/src/lib.rs").read_text()
    write(work/"sources.in",plan[plan.index("pub const RUNNER_OWNED_SOURCES:"):plan.index("/// An admitted resource's answer boundary.")])
    shutil.copy("oracle/strings.rs",work)
    for file in ("text.rs","windows.rs","reason.rs"):
        shutil.copy(P("oracle/adapter")/file,work)
    run("rustc","--edition=2021","-O","strings.rs","-L","abi","-lstatic=origin",cwd=work)
    n,bad=map(int,run(work/"strings",cwd=work).split())
    assert n>=1000000 and bad>0
    stage["generated"]=dict(per_entry=n,invalid_utf8=bad,entries=["ce_origin_url","ce_origin_keyword","ce_own_app_sources","ce_has_app_sources","ce_act_by_name","ce_origin_catalog","ce_origin_stage","ce_origin_resume","ce_origin_reason"])

def numbers(run,stage):
    shutil.copy("oracle/numbers.rs",work)
    plan=(rust/"engine/core-plan/src/state.rs").read_text()
    write(work/"maximum.in",re.search(r"^pub const MAX_CLOCK: .*;",plan,re.M)[0]+"\n")
    run("rustc","--edition=2021","-O","numbers.rs","-L","abi","-lstatic=origin",cwd=work)
    n,x,y=map(int,run(work/"numbers",cwd=work).split())
    assert n>=1000000 and x>=7 and y>=7
    stage["floating_point"]=dict(cases=n,edge64=x,edge32=y)
