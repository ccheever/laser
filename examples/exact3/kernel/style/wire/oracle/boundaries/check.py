"""Recheck non-equivalent survivors with direct boundary probes."""
from pathlib import Path
import csv, hashlib, json, os, runpy, sys

here=Path(__file__).resolve().parent
os.chdir(here.parents[2])
sys.path.insert(0,str(Path("oracle").resolve()))
import check as c, writers, sweep_inputs
from focus import focus

def verify():
    impl=runpy.run_path(str(here.parent/"run.py"))
    fixture=(here/"replay.lsrk").read_text()
    src=impl["code"]()
    with (here/"mutations.tsv").open() as f:
        faults=list(csv.reader(f,delimiter="\t"))
    # Retain every declaration reachable from the probe.
    marker="\n// Wire boundary checks.\n"
    body=focus(src+marker,marker,fixture)
    work=c.work/"wire_boundary"
    work.mkdir(exist_ok=True,parents=True)
    control=work/"control.lsrk"
    control.write_text(body+fixture)
    report=json.loads(c.run(c.laser,"test",control,"--json"))
    assert report["ok"] and report["arms"]==c.arms and report["passed"]
    wasm=work/"control.wasm"
    c.run(c.laser,"build",control,"--release","--target=wasm32","--lean","-o",wasm,"--json")
    names=json.loads(c.run("node","oracle/wasm.mjs",wasm))
    assert len(names)==report["passed"]
    key=dict(control=hashlib.sha256(control.read_bytes()).hexdigest(),
             script=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
             faults=faults,tools=sweep_inputs.toolchain())
    cache=here/"results.json"
    if cache.exists() and os.environ.get("KS_FORCE_FAULTS")!="1":
        data=json.loads(cache.read_text())
        if data["inputs"]==key and data["refused"]==[r[0] for r in faults]:
            return data
    jobs=[]
    for name,old,new in faults:
        assert body.count(old)==1 and old!=new,(name,body.count(old))
        path=work/(name+".lsrk")
        path.write_text(body.replace(old,new)+fixture)
        jobs.append((name,path))
    refused=writers.refuse(jobs,c.run,c.laser,c.arms)
    data=dict(inputs=key,passed=report["passed"],wasm=names,refused=refused,
              commands=c.stage.get("commands",[]))
    cache.write_text(json.dumps(data,indent=2)+"\n")
    return data

if __name__=="__main__":
    data=verify()
    print("Extra boundary probes",data["passed"],"refusals",len(data["refused"]))
