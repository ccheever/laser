"""Inject early returns into scratch adapters, never into the Rust oracle."""
from pathlib import Path
import re
from native import dependencies


def reject_bypasses(d,run,rustc,env,root,libs):
    work=d/"bypass"
    work.mkdir()
    target=work/"adapter"
    target.mkdir()
    original=Path("oracle/adapter")
    helper="""
fn skip(name:&str)->bool {
    std::env::var("CH_SKIP").as_deref()==Ok(name)
}
"""
    cases={
        "queue":dict(price="Ok(Price{packet:0,record:0})",push="()",settle="()",step="Step::Idle"),
        "source":dict(batch_price="Err(StoreRefusal::Busy)",error='""',frame="Err(())",
                      open='Err("")',read='Err("")',page='Err("")',apply="Applied::Deferred",
                      apply_with_schema="Applied::Deferred",end_grant="()",reclaim="(Ok(true),true)",
                      coverage='Err("")',begin_page='Err("")',cancel_page='Ok(())'),
        "view":dict(read='Err("")',lease="0",take='Err("")'),
    }
    for module,methods in cases.items():
        src=(original/(module+".rs")).read_text()
        for method,value in methods.items():
            pos=re.search(r"\bfn "+method+r"\b[^{]*\{",src).end()
            src=src[:pos]+f' if crate::skip("{module}.{method}") {{ return {value}; }}\n'+src[pos:]
        if module=="queue":
            src=src.replace("k.create(0).unwrap();",'if !crate::skip("queue.default") { k.create(0).unwrap(); }')
        (target/(module+".rs")).write_text(src)
    (target/"lib.rs").write_text((original/"lib.rs").read_text()+helper)
    (work/"generated.rs").write_text(Path("oracle/generated.rs").read_text()+helper)
    run(*rustc,"--crate-name","bypassed","--crate-type","rlib",*dependencies(libs),"-L",d,"-lstatic=q",
        target/"lib.rs","-o",work/"libbypassed.rlib")
    env["ORIGINAL_QUEUE"]=str(root/"store/collection-host/tests/queue.rs")
    (work/"original.rs").write_text("""
include!(env!("ORIGINAL_QUEUE"));
#[test]
fn settle_empty() {
    let mut baseline=original::queue::Queue::default();
    let mut adapted=Queue::default();
    baseline.settle();
    adapted.settle();
    assert_eq!(baseline.step(&mut Trace::default()),adapted.step(&mut Trace::default()));
}
""")
    run(*rustc,"--test",work/"original.rs",
        "--extern","original="+str(libs["exact_collection_host"]),
        "--extern","exact_collection_host="+str(work/"libbypassed.rlib"),
        "-L","dependency="+str(libs["exact_collection_host"].parent),"-o",work/"queue")
    run(*rustc,work/"generated.rs",*dependencies(libs),'--cfg','target_arch="wasm32"',
        "-Aexplicit_builtin_cfgs_in_flags","-L",d,"-lstatic=q","-lstatic=source","-o",work/"messages")
    cases["queue"]["default"]=None
    rejected=[]
    for group,cmd in [(["queue"],[work/"queue","--test-threads=1"]),(["source","view"],[work/"messages",128])]:
        env.pop("CH_SKIP",None)
        run(*cmd)
        for module in group:
            for method in cases[module]:
                name=module+"."+method
                env["CH_SKIP"]=name
                log=run(*cmd,reject=True)
                assert "panicked" in log,(name,log[-300:])
                rejected.append(name)
                print("bypass rejected",name,flush=True)
    env.pop("CH_SKIP",None)
    return rejected
