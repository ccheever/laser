"""One invocation regenerates the recorded inputs and checks all three files."""
from pathlib import Path
from hashlib import sha256
import json
import os
import platform
import re
import subprocess
import sys
import time

root=Path.cwd()
sys.path.insert(0,str(root.parent/"oracle"))
import compiler_guard

work=Path(os.environ["AT_WORK"])
pin=compiler_guard.identity()
assert sys.argv[1:] in ([],["build"])
build=len(sys.argv)>1
host=platform.system()
commands=[]


def run(script,*args):
    cmd=[sys.executable,"-B","oracle/"+script+".py",*args]
    log=work/(script+"-result.log")
    start=time.monotonic()
    with log.open("w") as stream:
        status=subprocess.call(cmd,stdout=stream,stderr=subprocess.STDOUT)
    text=log.read_text()
    if status:
        print(text[-2500:],file=sys.stderr)
        raise SystemExit(status)
    print(script,text.strip().splitlines()[-1] if text.strip() else "ok",flush=True)
    commands.append(dict(cmd=" ".join(["python3",*cmd[1:]]),exit=status,seconds=round(time.monotonic()-start,3)))
    compiler_guard.verify(pin)
    return text


def counts(text,pattern):
    ok,total=map(int,re.search(pattern,text).groups())
    return dict(approved=ok,residual=total-ok)


def passed(path):
    data=json.loads((work/path).read_text())
    assert data["ok"] and len(data["arms"])==3
    return data["passed"]


execute=host=="Darwin" and not build
log=run("check",*(["build"] if build else ["swift"] if execute else []))
record=json.loads((work/("compiled.json" if execute else "replay.json")).read_text())
plans=run("access",*sys.argv[1:])
run("sweep")
ledger=json.loads(Path("oracle/sweeps.json").read_text())
assert set(ledger)==set(Path("order").read_text().splitlines())
mutations={name:row["refused"] for name,row in ledger.items()}
n=passed("native.log")
m=passed("access-native.log")
assert n==sum(record["counts"].values())+record["controls"]+1 and m==6
assert f"{n} Wasm replays" in log and f"{m} Wasm replays" in plans
assert all(record[key]==val for key,val in pin.items())
if execute:
    recorded=json.loads(Path("oracle/initial-swift.json").read_text())["swift"]
    assert [(x["output"],x["sources"]) for x in record["swift"]]==[(x["output"],x["sources"]) for x in recorded]
    (work/"swift-inputs.json").write_text(json.dumps(record["swift"],indent=2)+"\n")
    del record["swift"]
record.update(host=platform.platform(),commands=commands,harvested=not build,swift_builds=37 if execute else 0,
              library=counts(log,r"(\d+)/(\d+) CheckIr sites approved by Lean"),
              wasm=counts(log,r"LEAN (\d+)/(\d+)"),admission_wasm=counts(plans,r"LEAN (\d+)/(\d+)"),
              admission_sha256=sha256(Path("oracle/admission.jsonl").read_bytes()).hexdigest(),
              per_arm=dict(requests_and_controls=n,admission=m),
              arms=["native-o3","native-asan-ubsan","pilot","wasm32"],
              mutations_refused=mutations,rung=2,rung3=False)
compiler_guard.verify(pin)
Path("evidence.json").write_text(json.dumps(record,indent=2)+"\n")
print(n,m,mutations,flush=True)
