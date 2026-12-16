"""Run the original group oracle, the added replay and two integration checks."""
from pathlib import Path
import json, os, re, sys
import extended as e
import campaign, controls
from adapter import overlay, dependent

g=e.g
g.S=e.base
pin=g.run([g.laser,"--version"],"compiler")
assert re.search(r'git=(\w+)',pin)[1]==os.environ["K_PIN"]
g.main()
g.S=e.work
data=json.loads(Path("evidence.json").read_text()) if g.mode!="test" else {}
info=dict(lean=e.build())
rows=e.capture()
info.update(replay=e.replay(rows),vectors_sha256=e.f.digest(rows.encode()))
if g.mode!="test":
    info["sweeps"]=campaign.verify()
info["integration"]=overlay.run()
info["controls"]=controls.run()
info["dependent"]=dependent.run()
print("clock",info["integration"]["stock"],"matched",info["integration"]["matched"],info["dependent"])
if g.mode!="test":
    data.update(extended=info,commands=g.commands)
    Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
assert info["integration"]["matched"],info["integration"]["adapter"]["FAILED"]
if g.mode!="test":
    assert not info["sweeps"]["unresolved"],info["sweeps"]["unresolved"]
