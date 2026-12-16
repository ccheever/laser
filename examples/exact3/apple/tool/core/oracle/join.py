"""Exercise the lead's actual source join, including private plan readers."""
from pathlib import Path
import os,sys,json
os.chdir(Path(__file__).resolve().parents[2])
sys.path.insert(0,str(Path("oracle").resolve()))
import combined

if __name__=="__main__":
    groups=[row["group"] for row in combined.manifest() if (Path(row["group"])/"order").exists() or list(Path(row["group"]).glob("*.lsrk"))]
    assert {"catalogue","packages","selection","core"}<=set(groups)
    result=combined.build(groups)
    Path(os.environ["AT_WORK"],"combined.json").write_text(json.dumps(result,indent=2))
