"""The offline build uses only saved inputs. Default also harvests the pinned cases."""
from pathlib import Path
import json
import os
import platform
import re
import shutil
import subprocess
import sys
import time

root=Path.cwd()
sys.path.insert(0,str(root.parent/"oracle"))
import compiler_guard

assert sys.argv[1:] in ([],["build"])
work=Path(os.environ["AT_WORK"])
pin=compiler_guard.identity()
build=len(sys.argv)>1
execute=platform.system()=="Darwin" and not build
commands=[]
suites={}


def run(name,*args):
    cmd=[sys.executable,"-B","oracle/"+name+".py",*args]
    log=work/(name+"-result.log")
    start=time.monotonic()
    with log.open("w") as stream:
        status=subprocess.call(cmd,stdout=stream,stderr=subprocess.STDOUT)
    text=log.read_text()
    if status:
        print(text[-2800:],file=sys.stderr)
        raise SystemExit(status)
    commands.append(dict(command=" ".join(["python3",*cmd[1:]]),exit=status,seconds=round(time.monotonic()-start,3)))
    compiler_guard.verify(pin)
    return text


def totals(log,pattern):
    approved,total=map(int,re.search(pattern,log).groups())
    return dict(approved=approved,residual=total-approved)


for name,script in [("bar","bar_check"),("journey","journey_check"),("field","field_check"),("plan","plans")]:
    args=["build"] if build else ["swift"] if name=="bar" and execute else []
    log=run(script,*args)
    result=json.loads((work/(name+"-results.json")).read_text())
    assert all(result[k]==v for k,v in pin.items())
    native=json.loads((work/"native.log").read_text())
    assert native["ok"] and len(native["arms"])==3
    n=native["passed"]
    count=result.get("distinct",result.get("requests",result.get("original_requests",result.get("plans"))))
    assert n==count+result.get("controls",0) and f"{n} Wasm replays" in log
    shutil.copyfile(work/"native.log",work/(name+"-native.json"))
    for k in pin:del result[k]
    result.update(per_arm=n,wasm=totals(log,r"LEAN (\d+)/(\d+)"))
    if name!="plan":
        result["library"]=totals(log,r"(\d+)/(\d+) CheckIr sites approved by Lean")
    suites[name]=result
    print(name,n,"passed per arm",flush=True)
assert len({suites[k]["k"] for k in ("bar","journey","field")})==1
if execute:
    run("fixture")
run("sweep")
faults={}
for file in Path("order").read_text().splitlines():
    row=json.loads((Path("oracle")/(Path(file).stem+"-sweep.json")).read_text())
    assert all(row["inputs"][k]==v for k,v in pin.items())
    faults[file]=dict(seeded=len(row["rows"]),refused=row["refused"],equivalent=len(row["rows"])-row["refused"])
compiler_guard.verify(pin)
record=dict(**pin,rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),exact3_pin=os.environ["EXACT3_PIN"],host=platform.platform(),
            invocation="./check.sh build" if build else "./check.sh",commands=commands,
            fresh_oracle=not build,original_compile_and_rotation_tests=2 if execute else 0,
            suites=suites,arms=["native-o3","native-asan-ubsan","pilot","wasm32"],
            passed_per_arm=sum(s["per_arm"] for s in suites.values()),mutations=faults,
            rung=2,rung3=False,simulator="unobserved")
Path("evidence.json").write_text(json.dumps(record,indent=2)+"\n")
print(record["passed_per_arm"],"per arm",faults,flush=True)
