"""Probe each runtime seam using the same passing test in both builds."""
import json, os
from check import run, work
from suites import outcomes

plain="refusal_remedies::a_conditional_handler_is_told_to_be_one_action_that_chooses"
# The two text dispatch paths share an ABI entry. Split the probes by flag.
entries={
    "compile":("cli_preflight_cases_step",plain,"2"),
    "compile_warned":("cli_preflight_cases_step",
        "miswiring::a_swipe_action_outside_its_scroll_is_named_with_its_repair","2"),
    "order":("cli_preflight_cases_order",
        "seeded_manifest_refusals_are_aggregated_and_build_preserves_output","-2"),
    "warnings":("cli_preflight_cases_warnings",
        "miswiring::an_image_source_that_is_neither_a_symbol_nor_a_file_is_named_with_its_repair","false"),
    "lexer":("cs_lex",plain,"CsLexResult { status: 99, ..Default::default() }"),
    "publication":("cli_publish_plan_output",
        "regressions::plan_output_refusal_preserves_the_admission_sidecar","99"),
}

def hook(name):
    key='"'+name+'"'
    if name=="cli_preflight_cases_step":
        key='if warned { "compile_warned" } else { "compile" }'
    else:
        key=next('"'+k+'"' for k,v in entries.items() if v[0]==name)
    bad=next(v[2] for v in entries.values() if v[0]==name)
    return f"""
    if let Some(dir)=std::env::var_os("PF_TRACE") {{
        let entry={key};
        std::fs::File::create(std::path::Path::new(&dir).join(entry)).unwrap();
        if std::env::var("PF_FAULT").as_deref()==Ok(entry) {{ return Ok({bad}); }}
    }}
    """

def binaries(prefix):
    artifacts=[json.loads(s) for s in (work/(prefix+"-cargo.log")).read_text().splitlines()
               if s.startswith('{"reason":"compiler-artifact"')]
    return {a["target"]["name"]:a["executable"] for a in artifacts if a["target"]["kind"]==["test"]}

def controls(rust,tree):
    stock,adapted=binaries("reference"),binaries("adapter")
    trace=work/"probe-trace"
    trace.mkdir(exist_ok=True)
    os.environ["PF_TRACE"]=str(trace)
    results={}
    for key,(abi,test,_) in entries.items():
        suite="it" if test.startswith(("miswiring::","refusal_remedies::")) else "preflight"
        def probe(root,build,mode):
            os.environ.update(EXACT_ROOT=str(root),CARGO_MANIFEST_DIR=str(root/"contract/cli"))
            os.environ["PF_FAULT"]=key if mode=="corrupt" else ""
            marker=trace/key
            marker.unlink(missing_ok=True)
            output=run(build[suite],"--exact",test,cwd=root/"contract/cli",
                       log=key+"-"+mode+".log",allow=(101,) if mode=="corrupt" else ())
            status=outcomes(output)
            assert set(status)=={test}
            return marker.exists(),status[test]
        # The unmodified implementation must satisfy the test but fail
        # the runtime check. Corrupt only this entry after a real K call.
        positive=probe(tree,adapted,"positive")
        bypass=probe(rust,stock,"stock")
        corrupt=probe(tree,adapted,"corrupt")
        assert positive==(True,"ok"),(key,positive)
        assert bypass==(False,"ok"),(key,bypass)
        assert corrupt==(True,"FAILED"),(key,corrupt)
        results[key]=dict(binding=abi,test=test,stock_refused=not bypass[0],
                          corruption_refused=corrupt[1]=="FAILED")
        print("Probe",key,"passed")
    for key in ("PF_TRACE","PF_FAULT"): os.environ.pop(key)
    return dict(entries=results,stock_refused=sum(v["stock_refused"] for v in results.values()),
                corruption_refused=sum(v["corruption_refused"] for v in results.values()))
