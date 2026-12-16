"""Run only the lead's read-only inventory and joined build in scratch."""
import json
from pathlib import Path
import sys
sys.path.insert(0,'oracle')
import combined
import inventory

groups=[row["group"] for row in combined.manifest() if list(combined.sources(row["group"]))]
assert "navigation" in groups and "devices" in groups
combined.WORK.mkdir(exist_ok=True)
result=combined.build(groups)
result["sources"]=len(result.pop("order"))
result["inventory"]=inventory.audit()
Path(combined.WORK/"join.json").write_text(json.dumps(result,indent=2)+'\n')
