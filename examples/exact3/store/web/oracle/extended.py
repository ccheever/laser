"""Run the scheduled replay/open cases separately from the active suites."""
import json
import os
from pathlib import Path
import re
import shlex
import subprocess as sp

lane=Path(os.environ["LANE_ROOT"])
d=lane/"scratch/web"
env=dict(os.environ,SW_BINDINGS=str(d/"web.rs"),SW_LIB=str(d))
args=["cargo","test","--release","--offline","--locked","-p","exact-store-web",
      "-p","exact-store-web-host","--","--ignored","--test-threads=1",
      "checks::open_law::","checks::replay_law::"]
log=d/"extended.log"
with log.open("w") as out:
    p=sp.run(args,cwd=d/"overlay",stdout=out,stderr=sp.STDOUT,env=env)
data=log.read_text()
if p.returncode:
    raise RuntimeError(data[-3000:])
tests=re.findall(r"^test (checks::(?:open_law|replay_law)::\w+) \.\.\. ok$",data,re.M)
assert len(tests)==4,tests
path=d/"evidence.next.json"
evidence=json.loads(path.read_text())
assert evidence["compiler_pin"]==(Path(os.environ["KPORT"])/"compiler-pin").read_text().strip()
evidence["rung3"]["extended"]={"commands":[shlex.join(args)],"passed":len(tests),"cases":tests}
path.write_text(json.dumps(evidence,indent=2)+"\n")
path.replace("evidence.json")
print("Additional ignored-by-default cases",len(tests))
