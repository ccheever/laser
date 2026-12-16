"""Use the lead's verifier and invalidate prior seed results on compiler changes."""
from pathlib import Path
import json,os,sys
sys.path.insert(0,"oracle")
sys.argv=["oracle/group.py","geometry"]
from group import start,group
from check import laser,run,evidence
seed=group/"seeds.json"
if seed.exists() and json.loads(seed.read_text())["compiler"]!=os.environ["K_PIN"]:
    # Do not remove a tracked baseline if the new verification is interrupted.
    import seed_cache
    inputs=seed_cache.inputs
    seed_cache.inputs=lambda *args: dict(inputs(*args),compiler=os.environ["K_PIN"])
evidence["laser_version"]=run(laser,"--version").strip()
start()
from routes import audit
evidence["route_controls"]=audit()
from floats import compare
evidence["float_cases"]=compare()
(group/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
