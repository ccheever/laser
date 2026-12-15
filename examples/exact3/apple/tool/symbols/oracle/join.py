"""Optional combined check. Assemble via the lead's graph in writer order."""
import os, sys, json
from pathlib import Path

root=Path.cwd()
folder=Path(os.environ["TMPDIR"])
os.environ["AT_WORK"]=str(folder)
os.chdir(root.parent)
sys.path.insert(0,str(Path("oracle").resolve()))
import combined

groups=[row["group"] for row in combined.manifest() if list(combined.sources(row["group"]))]
result=combined.build(groups)
result["sources"]=len(result.pop("order"))
result["compiler_pin"]=os.environ["K_PIN"]
(root/"joined.json").write_text(json.dumps(result,indent=2)+"\n")
