"""Differential replay of generated frames against both stateful engines."""
import json
from pathlib import Path
from bypass import reject_bypasses, substitute_answers
from native import dependencies


def compare(d,run,rustc,env,root,libs,rounds):
    src=root/"store/collection-host/src"
    env.update(SOURCE=str(src/"source.rs"), VIEW=str(src/"view.rs"),SCHEMA=str(src/"schema.rs"))
    run(*rustc,"oracle/generated.rs",*dependencies(libs),'--cfg','target_arch="wasm32"',
        "-Aexplicit_builtin_cfgs_in_flags","-L",d,"-lstatic=q","-lstatic=source","-o",d/"generated")
    float_cases=int(run(d/"generated","--float"))
    assert float_cases==24
    vectors=Path("oracle/direct.jsonl").read_text()
    assert run(d/"generated","--read-vectors")==vectors
    assert run(d/"generated","--direct")==vectors
    pages=Path("oracle/pages.jsonl").read_text()
    assert run(d/"generated","--pages")==pages
    large=run(d/"generated","--large")
    print(large,flush=True)
    lookup,*sizes=large.splitlines()
    rows=[int(line.split()[1]) for line in sizes]
    assert rows==[250,500,1000,2000,4000]
    lookup_size=int(lookup.split()[1])
    assert lookup_size>32768
    counts=json.loads(run(d/"generated",rounds))
    assert len(counts)==15 and all(n==rounds for op,n in enumerate(counts) if op!=3)
    print("source and view",counts,flush=True)
    return dict(float_cases=float_cases,seed="5ca1ab1e519d1ff0",by_opcode=counts[:13],unknown_source=counts[13],unknown_view=counts[14],direct=len(vectors.splitlines()),pages=len(pages.splitlines()),page_sizes=rows,lookup_frame_bytes=lookup_size)


def differential(d,run,rustc,env,root,libs):
    rounds=1_000_000
    result=compare(d,run,rustc,env,root,libs,rounds)
    result["adapter_faults"]=adapter_faults(d,run,rustc,env,libs)
    result["rejected_bypasses"]=reject_bypasses(d,run,rustc,env,root,libs)
    result["adapter_calls"],result["adapter_outputs"]=adapter_calls(d,run,rustc,env,libs)
    assert set(result["rejected_bypasses"]) <= set(result["adapter_calls"])
    release=Path(env["CARGO_TARGET_DIR"])/"wasm32-unknown-unknown/release"
    for name,file in [("canonical","exact_collection_host.wasm"),("slab","examples/projected_collection.wasm")]:
        stats=json.loads(run("node","oracle/generated.mjs",d/(name+".wasm"),release/file,rounds))
        assert stats["accepted"]+stats["refused"]==rounds
        print(name,stats,flush=True)
        result[name]=stats
        opened=json.loads(run("node","oracle/opened.mjs",d/(name+".wasm"),release/file,rounds))
        assert opened["ok"]+opened["refused"]==rounds
        print(name,"opened",opened,flush=True)
        stats["opened"]=opened
    return result


def adapter_faults(d,run,rustc,env,libs):
    # Link the same adapter against a defective K library. Demand the
    # specific wrong answer from each call, so a panic cannot count.
    from publication import source_code
    import shutil
    baseline=run(d/"generated","--stock-probe")
    assert run(d/"generated","--probe")==baseline
    assert baseline.splitlines()==["ok","ok","supply a source read","ok","supply a view request"]+["ok"]*5,baseline
    code=source_code()
    faults=[
        ("op==CH_RESUME and r.pos==r.end: return CH_RESUME","op==CH_RESUME and r.pos==r.end: return 33"),
        ("h[6]=key\n\treturn CH_LOOKUP","h[6]=key\n\treturn 35"),
        ("op!=CH_RESUME and op!=CH_LOOKUP: return 34","op!=CH_RESUME and op!=CH_LOOKUP: return 36"),
        ("\n\t\treturn CH_OPEN_VIEW\n","\n\t\treturn 44\n"),
        ("\n\treturn 47\n","\n\treturn 42\n"),
        ("return CH_COVERAGE","return 38"),
        ("return CH_BEGIN","return 40"),
        ("return CH_CANCEL","return 41"),
        ("if light: return CH_PROBE","if not light: return CH_INVALID"),
        ("if port[1]==0: return CH_EMPTY","if port[1]==0: return 42"),
    ]
    for old,new in faults:
        assert code.count(old)==1,old
        code=code.replace(old,new)
    work=d/"faulted"
    work.mkdir()
    src=work/"source.lsrk"
    src.write_text(code)
    run(env["LASER"],"build",src,"--lean","--release","--emit-abi",work/"so","--static-lib",work/"libsource.a")
    shutil.copyfile(d/"libq.a",work/"libq.a")
    run(*rustc,"oracle/generated.rs",*dependencies(libs),'--cfg','target_arch="wasm32"',
        "-Aexplicit_builtin_cfgs_in_flags","-L",work,"-lstatic=q","-lstatic=source","-o",work/"generated")
    got=run(work/"generated","--probe").splitlines()
    expected=["supply a source or collection ID","supply a collection key","remove trailing lookup bytes",
              "supply a window demand","supply a view request identity",
              "remove trailing coverage bytes","remove trailing span bytes","supply a page ticket",
              "supply a valid collection batch","supply a view request identity"]
    assert got==expected,("K faults hidden by adapter",got)
    print("K faults observed through source and view",got,flush=True)
    return dict(calls=["resume","lookup","source read 4","open","view read 15",
                       "coverage","begin_page","cancel_page","apply","take"],errors=got)


def adapter_calls(d,run,rustc,env,libs):
    """Trace only returned K calls in a separate build of the actual adapters."""
    import re
    # The bindings put the closing brace at the indentation of the
    # signature. Restrict instrumentation to FFI and owner methods.
    wrapper=re.compile(r"^(?P<i> *)pub fn (?:r#)?(?P<name>ch_\w+|create|push|control|drive|packet|copy|ticket)\(.*?\) -> (?P<ty>Result<[^\n]+>) \{\n(?P<body>.*?)^(?P=i)\}",re.M|re.S)
    changes={
        "ch_record_schema":'if crate::fault("ch_record_schema") { dst[0]^=128; }',
        "ch_schema":'if crate::fault("ch_schema") { spec[0]=0; }',
        "ch_bare":'if crate::fault("ch_bare") { dst[0]^=1; }',
        "ch_source":'if crate::fault("cancel") && op==6 {return Ok(41);}',
        "ch_reply":'if crate::fault("ch_reply") { dst[0]^=128; }',
        "ch_reason":'if crate::fault("ch_reason") {return Ok(6);}',
        "ch_lifetime":'''if op==24 && crate::fault("open") {return Ok(51);}
            if op==26 && crate::fault("end") {return Ok(0);}
            if op==27 && phase==2 && crate::fault("reclaim") {return Ok(1);}''',
        "ch_batch_result":'if crate::fault("ch_batch_result") {commit[1]^=1;}',
        "ch_view_finish":'''if command==7 && crate::fault("receipt") {dst[0]^=128;}
            if command==15 && crate::fault("take") {return Ok(50);}''',
        "ch_lease":'if crate::fault("ch_lease") {return Ok(0);}',
        "ch_price":'if crate::fault("ch_price") {dst[0]^=1;}',
        "ticket":'if crate::fault("ticket") {return Ok(123);}',
        "push":'if crate::fault("push") {self.control(index,0)?;}',
        "create":'if crate::fault("create") {self.control(index,0)?;}',
        "control":'if crate::fault("control") {self.push(index,0,123,&[42])?;}',
    }
    def trace(m):
        name=m["name"]
        before=m[0][:m.start("body")-m.start()]
        return before+f'''    let result=(|| -> {m["ty"]} {{
{m["body"]}
    }})();
    if result.is_ok() {{ crate::returned("{name}"); {changes.get(name,"")} }}
    result
}}'''
    original={key:env[key] for key in ["K_SOURCE","K_QUEUE"]}
    try:
        for key,path in original.items():
            copy=d/(key+".rs")
            copy.write_text(wrapper.sub(trace,Path(path).read_text()))
            env[key]=str(copy)
        # Also inject the actual call-then-encode bypass from review B1
        # inside Source::read in a temporary build of the adapter.
        import shutil
        work=d/"effects"
        work.mkdir(exist_ok=True)
        shutil.copytree("oracle/adapter",work/"adapter",dirs_exist_ok=True)
        for file in ("generated.rs","calls.rs"):
            shutil.copyfile("oracle/"+file,work/file)
        path=work/"adapter/source.rs"
        text=path.read_text()
        anchor="0 => frame(&SCHEMA,"
        assert text.count(anchor)==1
        path.write_text(text.replace(anchor,'''0 if std::env::args().nth(2).as_deref()==Some("B1") => {
                let resume=self.0.resume(id).map_err(remedy)?;
                let _=frame(&SCHEMA,&resume);
                encode(&SCHEMA,&resume).map_err(|_| error(52))
            },
            '''+anchor))
        substitute_answers(work/"adapter")
        run(*rustc,work/"generated.rs",*dependencies(libs),'--cfg','target_arch="wasm32"',
            "-Aexplicit_builtin_cfgs_in_flags","--cfg","ch_calls","-L",d,"-lstatic=q","-lstatic=source","-o",d/"calls")
    finally:
        env.update(original)
    result=dict(map(json.loads,run(d/"calls","--calls").splitlines()))
    effects=dict(map(json.loads,run(d/"calls","--effects").splitlines()))
    assert result.keys() <= effects.keys()
    for entry in [*effects,"B1"]:
        log=run(d/"calls","--effects",entry,reject=True)
        method="source.read" if entry=="B1" else entry
        assert "discarded K output in "+method in log,log
    print("traced adapter paths",len(result),"output substitutions rejected",len(effects),"plus B1",flush=True)
    return result,dict(entries=len(effects),refused=len(effects),changes=effects,B1="refused")
