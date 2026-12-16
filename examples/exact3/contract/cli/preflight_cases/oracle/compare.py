from check import work, src, run, capture, os, Path, json
from suites import suite, adapt, names
from integration import stage
from build import providers
from probes import entries, controls
import re

def generated():
    run("rustc","--edition=2024","-O",src/"oracle/generated.rs","@dependencies.args",
        "--extern","cli_k=libcli_k.rlib","--extern","syntax_ffi=libsyntax_ffi.rlib","-o","generated")
    data=json.loads(run("./generated",log="generated.json"))
    assert data["per_entry"]>=1_000_000
    print("Generated",data)
    return data

def failure(name):
    output=(work/(name+".log")).read_text()
    start=output.index("---- miswiring::a_template_location_names_its_path stdout ----")
    return re.sub(r"\(\d+\) panicked at","(thread) panicked at","\n".join(output[start:].splitlines()[:4])).strip()


def assembled(evidence):
    rust=Path(os.environ["RUST_TREE"]).resolve()
    os.environ["EXACT_ROOT"]=str(rust)
    inputs,baseline=capture(rust,"reference")
    (work/"normalized.jsonl").write_text(''.join(json.dumps(r,sort_keys=True,separators=(',',':'))+'\n' for r in inputs))
    assert (work/"normalized.jsonl").read_bytes()==(src/"oracle/vectors.jsonl").read_bytes()
    expected,other=suite(rust,"stock")
    assert failure("stock")== (src/"oracle/stock-failure.log").read_text().strip()
    assert [k for k,v in expected.items() if v!="ok"]==["miswiring::a_template_location_names_its_path"]
    assert all(baseline[n]==s for n,s in expected.items())
    assert set(baseline)-set(expected)=={"capture::seeded_order","miswiring::remaining_template_inputs"}
    assert all(baseline[n]=="ok" for n in set(baseline)-set(expected))
    assert {row["case"] for row in inputs}==set(baseline)
    evidence["native"]=providers()
    tree=stage()
    evidence["generated"]=generated()
    adapt(tree)
    trace=work/"trace"
    trace.mkdir(exist_ok=True)
    for item in trace.iterdir(): item.unlink()
    os.environ["PF_TRACE"]=str(trace)
    observed,dependent=suite(tree,"adapted")
    assert all((trace/entry).exists() for entry in entries)
    assert failure("stock")==failure("adapted")
    assert observed==expected and dependent==other
    os.environ.pop("PF_TRACE")
    replayed,replay_cases=capture(tree,"adapter")
    assert replay_cases==baseline
    if inputs!=replayed:
        (work/"actual.jsonl").write_text(''.join(json.dumps(r,sort_keys=True,separators=(',',':'))+'\n' for r in replayed))
        for i,(x,y) in enumerate(zip(inputs,replayed)):
            if x!=y: print("first difference",i,x['case'],[k for k in x if x[k]!=y.get(k)]);break
        raise ValueError(f"capture mismatch: {len(inputs)} and {len(replayed)}")
    evidence["controls"]=controls(rust,tree)
    evidence["integration"]=dict(assigned=len(expected),passed=list(expected.values()).count("ok"),
        failed=[k for k,v in expected.items() if v=="FAILED"],dependent="exact-agent-mcp",
        dependent_passed=len(other),observed_calls=sorted(entries),matching_capture_rows=len(inputs),
        files={f:len(tests) for f,tests in names(rust).items()})
    return inputs

if __name__=="__main__":
    evidence={}
    assembled(evidence)
    print(evidence)
