"""Build the lead's production join in private scratch, without running other lanes."""
import json, os, sys
from pathlib import Path

group=Path.cwd()
os.chdir(group.parent)
os.environ["AT_WORK"]=os.environ["TMPDIR"]
sys.path.insert(0,str(Path("oracle").resolve()))
import combined

groups=[row["group"] for row in combined.manifest() if list(combined.sources(row["group"]))]
assert "typography" in groups
report=combined.build(groups)
report["compiler"]=os.environ["K_PIN"]
report["paths"]=len(report["order"])
report["local"]=[p for p in report.pop("order") if p.startswith("typography/")]
assert report["local"]==["typography/"+p for p in (group/"order").read_text().splitlines()]
(Path(os.environ["TYPO_OUT"])/"join.json").write_text(json.dumps(report,indent=2)+"\n")
