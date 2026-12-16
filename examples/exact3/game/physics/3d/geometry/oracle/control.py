"""Compare each failing Cargo target with the same unmodified target at the pin."""
import sys,json,os,re,subprocess
from pathlib import Path
sys.path.insert(0,"oracle")
from check import build,game,laser
from integration import summarize

def control():
    path=Path("geometry/integration.json")
    data=json.loads(path.read_text())
    data["laser_version"]=subprocess.check_output([laser,"--version"],text=True).strip()
    assert "git="+data["compiler"] in data["laser_version"]
    results=data["results"]
    assert all(results[key]["totals"][0]>0 for key in ("3d","queries","hulls","corpus"))
    assert results["corpus"]["totals"][0]>=15
    stock=data["stock"]={}
    for name,result in results.items():
        if not result["exit"]: continue
        cmd=result["commands"][0]["command"].copy()
        if name=="3d":
            text=(build/(name+".log")).read_text()
            # Reproduce every failure, including unexpected unit failures.
            targets=re.findall(r"error: test failed, to rerun pass .*?(--test [\w-]+|--lib|--doc)\x60?\s*$",text,re.M)
            if targets:
                i=cmd.index("--")
                cmd[i:i]=[word for target in targets for word in target.split()]
        log=build/("stock-"+name+".log")
        with log.open("w") as out:
            proc=subprocess.run(cmd,cwd=game,env=dict(os.environ,CARGO_PROFILE_DEV_DEBUG="0"),
                                stdout=out,stderr=subprocess.STDOUT)
        stock[name]=json.loads(json.dumps(summarize(log.read_text(),[dict(command=cmd,exit=proc.returncode)])))
        print("stock",name,proc.returncode,stock[name]["totals"],flush=True)
    data["matches_stock"]=all(stock[k]["failures"]==results[k]["failures"] and
                              stock[k]["exit"]==results[k]["exit"] for k in stock)
    data["rung3_passed"]=all(not r["exit"] for r in results.values())
    path.write_text(json.dumps(data,indent=2)+"\n")
    if not data["rung3_passed"]:
        print("Rung 3 failed. Identical original failures:",data["matches_stock"],flush=True)
    assert data["matches_stock"]

def publish():
    data=json.loads(Path("geometry/integration.json").read_text())
    ev=Path("geometry/evidence.json")
    report=json.loads(ev.read_text())
    assert report["compiler"]==data["compiler"] and report["exact3"]==data["exact3"]
    report["laser_version"]=data["laser_version"]
    report["integration"]={k:data[k] for k in ("results","stock","matches_stock","rung3_passed")}
    ev.write_text(json.dumps(report,indent=2)+"\n")
if __name__=="__main__": control()
