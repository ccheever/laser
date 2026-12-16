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
    import matrix
    import hashlib
    source=Path(os.environ["RUST_TREE"])
    report["sources"]={str(path.relative_to(source)):hashlib.sha256(path.read_bytes()).hexdigest()
        for path in [source/row.split(",")[0] for row in
                     (g.root/"coverage.csv").read_text().splitlines()[1:]]}
    report["rustflags"]=g.c.FLAGS
    report["benchmark"]={"reproduce":"./check.sh bench","samples":["oracle/bench.tsv","oracle/pump_bench.tsv"]}
    report["variants"]=matrix.variants(g)
    report["joined"]=matrix.joined(g)
    report["rung3"]={"claimed":False,"dependents":0,
                     "reason":"The Exact3 pin has no Cargo dependent of exact-android."}
    p.write_text(json.dumps(report,indent=2)+"\n")
