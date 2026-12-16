"""Use the engine harness with the edit group's own committed oracle."""
from pathlib import Path
import sys
import json

root = Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root.parent/"oracle"))
import section
from run import scratch
from bench import bench

mode = sys.argv[1] if len(sys.argv)>1 else "full"
if mode not in ("full","record","test","link","bench"):
    raise SystemExit("usage: ./check.sh [bench|record|test|link]")
if mode == "bench":
    section.main("edit","record")
    section.main("edit","link")
    bench()
else:
    section.main("edit",mode)
if mode=="full":
    evidence = root / "evidence.json"
    data = json.loads(evidence.read_text())
    for name in data["rungs"]["2"]["vectors"]:
        assert (scratch/(name+".bin")).read_bytes()==(root/"oracle/vectors"/(name+".bin")).read_bytes(),name
    data["rungs"]["1"]["source_owner"]=json.loads((scratch/"edit_owner.json").read_text())
    evidence.write_text(json.dumps(data,indent=2)+"\n")
