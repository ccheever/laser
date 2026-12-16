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


stock=None
if not build:
    # Refuse stale adapted sources after an interrupted integration.
    tree=work/"exact3"
    if tree.exists():
        reference=Path(os.environ["RUST_TREE"])
        for file in (reference/"apple/tool/src").rglob("*.rs"):
            assert file.read_bytes()==(tree/file.relative_to(reference)).read_bytes(),file
    run("stock")
    stock=json.loads((work/"navigation-stock.json").read_text())
    counts=[tuple(map(int,re.search(r"(\d+) passed; (\d+) failed; (\d+) ignored",line).groups())) for line in stock["results"]]
    assert counts==[(7,0,14),(6,0,36),(0,0,1)]
for name in ("helper","scroll","phase","plan","sheet","controller","fixtures","paint"):
    log=run(name+"_check",*(["build"] if build else []))
    result=json.loads((work/("nav-"+name+"-results.json")).read_text())
    assert all(result[k]==v for k,v in pin.items())
    native=json.loads((work/"native.log").read_text())
    assert native["ok"] and len(native["arms"])==3
    n=native["passed"]
    count=result["cases"]
    assert n==count+result.get("controls",0) and f"{n} Wasm replays" in log
    shutil.copyfile(work/"native.log",work/(name+"-native.json"))
    for k in pin:del result[k]
    result.update(per_arm=n,wasm=totals(log,r"LEAN (\d+)/(\d+)"))
    if name!="plan":
        result["library"]=totals(log,r"(\d+)/(\d+) CheckIr sites approved by Lean")
    suites[name]=result
    print(name,n,"passed per arm",flush=True)
run("sweep")
run("scroll_sweep")
run("probe_sweep")
run("sheet_sweep")
run("controller_sweep")
run("fixtures_sweep")
run("paint_sweep")
faults={}
for file in Path("order").read_text().splitlines():
    row=json.loads((Path("oracle")/(Path(file).stem+"-sweep.json")).read_text())
    assert all(row["inputs"][k]==v for k,v in pin.items())
    faults[file]=dict(seeded=len(row["rows"]),refused=row["refused"],equivalent=len(row["rows"])-row["refused"])
compiler_guard.verify(pin)
record=dict(**pin,rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),exact3_pin=os.environ["EXACT3_PIN"],host=platform.platform(),
            invocation="./check.sh build" if build else "./check.sh",commands=commands,
            fresh_oracle=not build,stock=stock,
            suites=suites,arms=["native-o3","native-asan-ubsan","pilot","wasm32"],
            passed_per_arm=sum(s["per_arm"] for s in suites.values()),mutations=faults,
            rung=2,rung3=False,simulator="unobserved")
(work/"navigation-build.json" if build else Path("evidence.json")).write_text(json.dumps(record,indent=2)+"\n")
print(record["passed_per_arm"],"per arm",faults,flush=True)
