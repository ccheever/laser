"""Run only this file's fixed comparisons in the mutation copy."""
from pathlib import Path
import json,os,subprocess,sys,tempfile,shutil
from extra import additional
name=sys.argv[1]
allfiles=Path("order").read_text().splitlines()
def inputs(name):
    paths=[f"vendor/symbols/{p}.lsrk" for p in ("names","io","ledger","escape","live")]
    for path in allfiles:
        paths.append(path)
        if path==name+".lsrk": break
    return list(map(Path,paths))
def run():
    lines=[line for p in inputs(name) for line in p.read_text().splitlines() if not line.startswith("from ") or line.startswith('from "types.lsrk"')]
    tests=additional(name)
    n=tests.count("pub fn test_")
    assert n
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as scratch:
        work=Path(scratch)
        shutil.copy(os.environ["MEASURE_TYPES"],work/"types.lsrk")
        (work/"suite.lsrk").write_text("\n".join(sorted(lines,key=lambda l:not l.startswith("from ")))+"\n"+tests)
        laser=os.environ["LASER"]
        if sys.argv[2]=="fast":
            subprocess.run([laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm"],cwd=work,stdout=subprocess.DEVNULL,check=True)
            subprocess.run(["node",str(Path("oracle/wasm.js").resolve()),str(n)],cwd=work,timeout=5,check=True)
        else:
            env=dict(os.environ)
            sdk=next(Path("/Library/Developer/CommandLineTools/SDKs").glob("MacOSX26*.sdk"),None)
            if sdk:env["SDKROOT"]=str(sdk)
            r=json.loads(subprocess.check_output([laser,"test","suite.lsrk","--json"],cwd=work,env=env))
            assert r["ok"] and r["passed"]==n and [e["status"] for e in r["entries"]]==["complete"]
if __name__=="__main__":run()
