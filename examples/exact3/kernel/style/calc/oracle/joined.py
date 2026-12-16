"""Lead entry point for the unchanged component controls and combined replay."""
from pathlib import Path
import json
import runpy
import sys

here = Path(__file__).resolve().parent
calc = runpy.run_path(str(here/"run.py"))
import check as c
from groups import declared

c.work.mkdir(parents=True,exist_ok=True)
body=calc["code"]()
declared(body)
path=c.work/"calc_joined.lsrk"
path.write_text(body+calc["tests"]()+(here/"boundaries/replay.lsrk").read_text()
                +(here/"actions/replay.lsrk").read_text()
                +(here/"value/replay.lsrk").read_text()+(here/"linked/replay.lsrk").read_text())
control=json.loads(c.run(c.laser,"test",path,"--json"))
assert control["ok"] and control["arms"]==c.arms and control["passed"]>0
receipts=runpy.run_path(str(here/"receipts.py"))
archive=receipts["archive"]
base=archive(calc,c.laser,"controls.json")
combined=archive(calc,c.laser,"actions/sweep.json")
value=archive(calc,c.laser,"value/sweep.json")
linked=receipts["current"](calc,c)
result=dict(tests=control["passed"],arms=c.arms,commands=c.stage["commands"],
            refused=list(linked["controls"]),linked=linked,
            historical_value_sweep=value,historical_action_sweep=combined,
            historical_refused=base["refused"]+base["boundaries"]["refused"])
(here.parent/"joined.json").write_text(json.dumps(result,indent=2)+"\n")
print(result["tests"],len(result["refused"]))
