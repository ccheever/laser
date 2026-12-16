"""Add the independent stock publication result to the evidence, including failures."""
import json, sys
from pathlib import Path

path=Path("evidence.json")
report=json.loads(path.read_text())
stock=json.loads(Path("stock.json").read_text())
assert report["rust_pin"]==stock["rust_pin"] and report["compiler_pin"]==stock["compiler_pin"]
assert report["rustc"]==stock["rustc"]
report["linked"]=stock["rung1"]
report["linked"]["ok"]=stock["ok"]
if not stock["ok"]:
    report["linked"]["error"]=stock["error"]
report["ok"]=not report.get("error") and stock["ok"]
report.pop("rung3",None)
if "mixed" in sys.argv[1:]:
    mixed=json.loads(Path("mixed.json").read_text())
    for key in ("rust_pin","rustc","compiler_pin","host"):
        assert mixed[key]==report[key]
    stage=report["rung3"]=dict(status="blocked",detail="mixed.json",complete=False,
        commands=mixed["rung1"]["commands"]+mixed["mixed"]["commands"])
    for suite,labels in (("web",("root","hatch","browser_files")),("dependent",("dependent",)),("viewport",("viewport",))):
        stage[suite]={k:sum(mixed["mixed"].get(label,{}).get(k,0) for label in labels)
                      for k in ("passed","failed","ignored")}
    stage["mixed_ok"]=mixed["ok"]
    report["ok"]=report["ok"] and mixed["ok"]
path.write_text(json.dumps(report,indent=2)+"\n")
