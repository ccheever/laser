"""Add the independent stock publication result to the evidence, including failures."""
import json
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
path.write_text(json.dumps(report,indent=2)+"\n")
