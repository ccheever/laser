"""Prove each mutation against unmodified test functions from the full replay."""
import hashlib
import json
from pathlib import Path
import subprocess
from replay_result import complete
from render import capture, clock, settlement, refusal


def probes(name):
    parts=[Path("oracle/private.lsrk").read_text()]
    from render import literal,compact
    engine=__import__("runpy").run_path("oracle/engine.py")["engine"]
    step=__import__("runpy").run_path("oracle/step.py")["step"]
    def host(i,x,seen,answer):
        return step(i,x,seen,answer,literal,compact)
    def trace(i,x,seen,answer):
        return engine(i,x,seen,answer,literal,compact)
    inputs={
        "step":("step",host,[0,1,2,3,17,31,43,44,45,46,47,48,49,52,53,54,56,59,62,64,66]),
        "engine":("engine",trace,[0,1,2,3,4,5,6,7,8,9,10,24,30,31,34,36]),
        "close":("vectors",capture,range(15)),
        "clock":("clock",clock,[0,3,10,15,19,31,32,35,36,37,40]),
        "settlement":("settlement",settlement,[0,1,2,3,4,27,28,29,30,51,52,54,57]),
        "refusal":("refusal",refusal,[0,3,7,9,13,16,19,20,23,26,27,48,49,50,59,61,64,67]),
    }
    path,render,indices=inputs[name]
    lines=Path("oracle",path+".jsonl").read_text().splitlines()
    for i in indices:
        parts.append(render(i,*json.loads(lines[i])))
    return parts


def check(laser,suite,source,tests,report):
    def execute(code,cases):
        suite.write_text(code+"\n"+cases)
        p=subprocess.run([laser,"test",suite,"--json"],text=True,capture_output=True)
        if p.returncode not in (0,1) or not p.stdout.startswith("{"):
            raise RuntimeError((p.stdout+p.stderr)[-900:])
        data=complete(json.loads(p.stdout),suite)
        assert data["ok"]==(p.returncode==0)
        assert data["passed"]+data["failed"]==cases.count("pub fn test_")
        return [r["name"] for r in data["entries"][0]["tests"] if r["status"]=="failed"]
    samples={}
    refused=[]
    for seed in Path("oracle/seeds.tsv").read_text().splitlines():
        old,new=seed.split("\t")
        assert source.count(old)==1,seed
        name,=[f.stem for f in Path(".").glob("*.lsrk") if old in f.read_text()]
        if name not in samples:
            parts=probes(name)
            assert all(block in tests for block in parts)
            sample="\n".join(parts)
            assert not execute(source,sample)
            samples[name]=sample
        faulty=source.replace(old,new)
        witnesses=execute(faulty,samples[name]) or execute(faulty,tests)
        assert witnesses,seed
        refused.append({"seed":seed,"witness":witnesses[0]})
        if len(refused)%10==0:
            print(len(refused),"faults rejected so far",flush=True)
    report["rejected"]=refused
    report["sample_sha256"]={k:hashlib.sha256(v.encode()).hexdigest() for k,v in samples.items()}
    print(len(refused),"targeted faults rejected")
