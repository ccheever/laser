"""Exercise the actual selection declarations on the plans built by field_turn."""
import re
from replay import *


def providers_for_plans():
    folder=root/"selection"
    names={}
    for path in (folder/"order").read_text().splitlines():
        text=(folder/path).read_text()
        for decl in re.finditer(r"^(?:pub )?(?:record|const|fn) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*",text,re.M):
            names[decl[1]]=decl[0]
    needed=set()
    queue=["at_selection_"+name for name in ["required_inputs","reports","native","native_hints"]]
    while queue:
        name=queue.pop()
        if name in needed:continue
        needed.add(name)
        queue.extend(set(re.findall(r"\b\w+\b",names[name]))&names.keys()-needed)
    return "\n\n".join(body for name,body in names.items() if name in needed)+"\n"


def plan_test(i,p):
    assert not p["derives"]
    # fields.rs asserts that these plans have no press cue or foreground blur.
    src=[f"pub fn test_at_forms_plan_{i}() -> bool:","\tfacets fuel",
         "\tvar slots: FixedArray[u32,1]=fixed_new()"]
    for key in ("nodes","events","bindings","pool","spans","text","tabs"):
        src.append(f"\tlet {key}="+literal(bytes(p[key])))
    checks=[
        ("reports","at_selection_reports(nodes:, events:)"),
        ("required",f'at_selection_required_inputs(nodes:, timer_count: {p["timers"]})'),
        ("hints","at_selection_native_hints(nodes:, bindings:, pool:, spans:, text:, tabs:, blur: false, press: false)"),
    ]
    for kind in ["Image","Svg"]:
        checks.append((kind,f'at_selection_native(nodes:, bindings:, derives: slots.as_slice().take(0), pool:, spans:, text:, name: b"{kind}")'))
    for key,call in checks:
        src.append(f"\tif {call}!={literal(p[key])}: return false")
    return "\n".join(src+["\treturn true\n"])


def main():
    pin=compiler_guard.identity()
    cases=[row[1] for line in (here/"fields.jsonl").read_text().splitlines() if (row:=json.loads(line))[0]=="plan"]
    assert len(cases)==11
    source=providers_for_plans()
    tests="\n".join(plan_test(i,p) for i,p in enumerate(cases))
    (work/"plans.lsrk").write_text(source+tests)
    native_report.run(work,env,"plans.lsrk",len(cases))
    (work/"plans_wasm.lsrk").write_text(source+tests.replace("pub fn test_at_", "@export_abi\npub fn test_at_"))
    run(env["LASER"],"build","plans_wasm.lsrk","--release","--lean","--target=wasm32","-o","plans.wasm")
    run("node",root/"oracle/wasm.js","plans.wasm",str(len(cases)))
    compiler_guard.verify(pin)
    report=dict(**pin,provider=sha256(source.encode()).hexdigest(),plans=len(cases),comparisons=5*len(cases))
    (work/"plan-results.json").write_text(json.dumps(report,indent=2)+"\n")


if __name__=="__main__":main()
