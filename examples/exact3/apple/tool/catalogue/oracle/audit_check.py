"""Exercise the linked audit and earlier provider entry points separately."""
import json
from pathlib import Path
import os
import sys

root=Path.cwd()
sys.path.insert(0,str(root/"oracle"))
import compiler_guard
import input_overlay
import plan_generated
import plan_tests
import watch_tests
import read_traces


def run():
    pin=compiler_guard.identity()
    work=Path(os.environ["AT_WORK"]).resolve()
    folder=Path(sys.argv[1]).resolve().parent/"joined"
    info=json.loads(Path(sys.argv[1]).read_bytes())
    import combined
    groups=[r["group"] for r in combined.manifest() if list(combined.sources(r["group"]))]
    body,order=combined.graph(groups)
    assert order==info["joined"]["order"]
    assert body.encode()==(folder/"apple_join.lsrk").read_bytes()
    adapters=Path(__file__).resolve().parent/"adapter"
    records={}
    records["read_traces"]=read_traces.check(folder/"read-traces",folder/"abi/apple_join.rs",folder/"libat.a")
    records["watch_traces"]=watch_tests.linked_traces(folder/"watch-traces",folder/"abi/apple_join.rs",folder/"libat.a")
    for label,kinds in [("providers","manifest host audit rule normalize record read visit configuration fresh"),
                        ("planner","plan read visit normalize"),
                        ("commands","compile force fresh"),
                        ("wrapper","wrapper launcher resident configuration fresh"),
                        ("reads","cfg_read configured unchanged"),
                        ("chain","chain"),
                        ("home","ancestor freeze"),
                        ("watch","watch"),
                        ("select","select"),
                        ("destinations","destinations"),
                        ("publisher","publisher"),
                        ("host_build","host_build device_build metadata_build"),
                        ("metadata","metadata"),
                        ("runtime","runtime runtime_flag runtime_names runtime_configs"),
                        ("cargo_rows","cargo_rows"),
                        ("handover","handover fixture"),
                        ("complete_module","plan read audit normalize visit fresh configuration compile force wrapper launcher resident cfg_read configured unchanged chain ancestor freeze watch select destinations publisher host_build device_build metadata_build metadata runtime runtime_flag runtime_names runtime_configs cargo_rows host manifest permission stamp private products hourly routing handover fixture"), ("tier","permission stamp private products hourly routing")]:
        os.environ["AT_WORK"]=str(work)
        input_overlay.check(folder,kinds.split(),adapters,info,probes=label!="complete_module")
        records[label]=json.loads((folder/"provider-check.json").read_bytes())
    os.environ["AT_WORK"]=str(work)
    reference=work/"audit-reference"
    reference.mkdir(exist_ok=True)
    assert plan_tests.harvest(reference,work/"exact3")==plan_tests.vectors.read_text()
    records["generated"]=plan_generated.compare(folder,reference)
    compiler_guard.verify(pin)
    result=dict(**pin,exact3_pin=os.environ["EXACT3_PIN"],**records)
    (folder/"audit-check.json").write_text(json.dumps(result,indent=2)+"\n")
    print("Compiler input comparisons",result["generated"]["cases"],flush=True)


if __name__=="__main__":
    run()
