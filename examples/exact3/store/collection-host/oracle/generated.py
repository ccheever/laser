"""Differential replay of generated frames against both stateful engines."""
import json
from pathlib import Path
from bypass import reject_bypasses
from native import dependencies


def compare(d,run,rustc,env,root,libs,rounds):
    src=root/"store/collection-host/src"
    env.update(SOURCE=str(src/"source.rs"), VIEW=str(src/"view.rs"),SCHEMA=str(src/"schema.rs"))
    run(*rustc,"oracle/generated.rs",*dependencies(libs),'--cfg','target_arch="wasm32"',
        "-Aexplicit_builtin_cfgs_in_flags","-L",d,"-lstatic=q","-lstatic=source","-o",d/"generated")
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
    return dict(seed="5ca1ab1e519d1ff0",by_opcode=counts[:13],unknown_source=counts[13],unknown_view=counts[14],direct=len(vectors.splitlines()),pages=len(pages.splitlines()),page_sizes=rows,lookup_frame_bytes=lookup_size)


def differential(d,run,rustc,env,root,libs):
    rounds=1_000_000
    result=compare(d,run,rustc,env,root,libs,rounds)
    result["adapter_faults"]=adapter_faults(d,run,rustc,env,libs)
    result["rejected_bypasses"]=reject_bypasses(d,run,rustc,env,root,libs)
    release=Path(env["CARGO_TARGET_DIR"])/"wasm32-unknown-unknown/release"
    for name,file in [("canonical","exact_collection_host.wasm"),("slab","examples/projected_collection.wasm")]:
        stats=json.loads(run("node","oracle/generated.mjs",d/(name+".wasm"),release/file,rounds))
        assert stats["accepted"]+stats["refused"]==rounds
        print(name,stats,flush=True)
        result[name]=stats
    return result


def adapter_faults(d,run,rustc,env,libs):
    # Link the same adapter against a defective K library. Demand the
    # specific wrong answer from each call, so a panic cannot count.
    from publication import source_code
    import shutil
    baseline=run(d/"generated","--stock-probe")
    assert run(d/"generated","--probe")==baseline
    assert baseline.splitlines()==["ok","ok","supply a source read","ok","supply a view request"]
    code=source_code()
    faults=[
        ("op==CH_RESUME and r.pos==r.end: return CH_RESUME","op==CH_RESUME and r.pos==r.end: return 33"),
        ("h[6]=key\n\treturn CH_LOOKUP","h[6]=key\n\treturn 35"),
        ("op!=CH_RESUME and op!=CH_LOOKUP: return 34","op!=CH_RESUME and op!=CH_LOOKUP: return 36"),
        ("\n\t\treturn CH_OPEN_VIEW\n","\n\t\treturn 44\n"),
        ("\n\treturn 47\n","\n\treturn 42\n"),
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
              "supply a window demand","supply a view request identity"]
    assert got==expected,("K faults hidden by adapter",got)
    print("K faults observed through source and view",got,flush=True)
    return dict(calls=["resume","lookup","source read 4","open","view read 15"],errors=got)
