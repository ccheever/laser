"""Run the lead driver and verify that the recorded tools built this receipt."""
import json
import os
from pathlib import Path
import re
import sys
import sweep

sys.path.insert(0,str(Path.cwd()/"oracle"))
import group as g

version=g.c.run([g.c.LASER,"--version"]).strip()
assert re.search(r"git=([0-9a-f]+)",version)[1]==os.environ["K_PIN"]
if g.mode=="sweep":
    sweep.run(g,sys.argv[3:])
    sys.exit()
if g.mode=="audit":
    sweep.run(g,[])
    g.mode="check"
g.main()
if g.mode=="check":
    p=g.root/"evidence.json"
    report=json.loads(p.read_text())
    key=sweep.digest(g)
    assert json.loads((g.oracle/"mutation-key.json").read_text())==key, "rerun ./check.sh sweep"
    report["mechanical"]["inputs"]=key
    report["mechanical"]["reproduce"]="./check.sh sweep"
    report["laser_version"]=version
    p.write_text(json.dumps(report,indent=2)+"\n")
