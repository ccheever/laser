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


def substitute_answers(target):
    """Call the whole adapter, then restore stock output in that adapter.
    Only the scratch build has access to the stock observations in calls.rs.
    """
    restore={
        "source":{
            "read":("source.read source.lookup","crate::stock_answer()"),
            "page":("source.page","crate::stock_answer()"),
            "frame":("source.frame source.frame_catalog","crate::stock_answer()"),
            "error":("source.error source.error_again","crate::stock_answer()"),
            "begin_page":("source.begin_page","crate::stock_answer()"),
            "cancel_page":("source.cancel_page","crate::stock_answer()"),
            "end_grant":("source.end_grant","self.0.end_grant(grant)"),
            "reclaim":("source.reclaim","crate::stock_answer()"),
            "apply":("source.apply source.apply_catalog source.repeated","crate::stock_apply()"),
            "apply_with_schema":("source.apply_with_schema","crate::stock_apply()"),
            "coverage":("source.coverage","crate::stock_answer()"),
            "batch_price":("source.batch_price",'''if let Commit::Oversize(mut size)=commit.take() {
                    size.actual=crate::stock_answer();
                    commit.set(Commit::Oversize(size));
                }
                answer'''),
        },
        "view":{name:("view."+name,"crate::stock_answer()") for name in ("lease","take","read")},
        "queue":{
            "price":("queue.price","stock::queue::price([(1,2)])"),
            # The stock state itself has a different type. Recreate its
            # initial/settled state or its single queued request in K.
            "default":("queue.default","crate::clean(Self::default)"),
            "settle":("queue.settle","crate::clean(|| { *self=Self::default(); self.settle(); })"),
            "push":("queue.push","""crate::clean(|| {
                *self=Self::default();
                self.push(Request {kind:Kind::Read,ticket:19,bytes:vec![42]});
            })"""),
            "step":("queue.step","""match answer {
                Step::Reply(_,v) => Step::Reply(crate::stock_ticket(),v),
                other => other,
            }"""),
        },
    }
    for module,methods in restore.items():
        path=target/(module+".rs")
        src=path.read_text()
        if module=="source":
            # The generic store is consumed once. Use the original open
            # mapping after K has returned its altered status.
            anchor="if status != 0 {"
            assert src.count(anchor)==1
            src=src.replace(anchor,'''if crate::discard("source.open") {
                return engine.map(Self).map_err(|_| "open the collection store and load its reclaim jobs");
            }
            '''+anchor)
        for method,(names,restore_body) in methods.items():
            entry=re.search(r"(?m)^( *)[^\n{]*\bfn "+method+r"\b[^{]*\{",src)
            start=entry.end()
            end=src.index("\n"+entry[1]+"}",start)
            src=(src[:start]+"\nlet answer=(|| {"+src[start:end]+"\n})();\n"+
                 'if crate::discard("'+names+'") { '+restore_body+' } else { answer }'+src[end:])
        path.write_text(src)
