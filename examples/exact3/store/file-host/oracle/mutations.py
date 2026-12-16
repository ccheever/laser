"""Replay fixed vectors on changed K. A previous sweep must match every input."""
import csv
import fcntl
import hashlib
import json
import os
from pathlib import Path
import time


def digest(data):
    return hashlib.sha256(data).hexdigest()


def slot():
    # This crate targets Unix. Even a four-group check runs at most two
    # mutation processes. On exit the kernel releases the descriptor.
    folder=Path(os.environ.get("FH_SWEEP_DIR",os.environ["CARGO_TARGET_DIR"]))
    while True:
        for i in range(2):
            lock=(folder/("fh-sweep-"+str(i)+".lock")).open("a")
            try:
                fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
                return lock
            except BlockingIOError:
                lock.close()
        time.sleep(1)


def sweep(group,raw,batches,evidence,replay):
    sources=set(map(Path,evidence["sources"]))
    sources.update(Path("vendor").rglob("*.lsrk"))
    sources.update(Path("oracle").glob("*.py"))
    sources.update((group/"oracle").rglob("*.py"))
    sources.update((Path("check.sh"),group/"join.txt"))
    trials={}
    programs={}
    for table,code,prefix in batches:
        sources.update([table,table.with_name("vectors.txt")])
        programs[str(table)]=digest(code.encode())
        with table.open() as stream:
            for name,a,b in csv.reader(stream,delimiter="\t"):
                assert raw.count(a)==1 and name not in trials,(table,name,a)
                trials[name]=(a,b,code,prefix+name)
    assert trials
    files=hashlib.sha256()
    for src in sorted(sources):
        files.update(str(src).encode()+b"\0"+hashlib.sha256(src.read_bytes()).digest())
    inputs=dict(source_sha256=digest(raw.encode()),files_sha256=files.hexdigest(),
                files=len(sources),tests=programs,compiler_pin=evidence["compiler_pin"],
                compiler_sha256=evidence["compiler_sha256"],host=evidence["host"],
                checker_sha256=digest(Path(os.environ["LASER_LEAN_CHECK"]).read_bytes()))
    report=group/"evidence.json"
    old=json.loads(report.read_text()) if report.exists() else {}
    prior=old.get("rung2",{})
    recorded=prior.get("rejected",{})
    def checksum(rows):
        return digest(json.dumps([inputs,rows],sort_keys=True).encode())
    result=evidence["rung2"]
    result["mutation_inputs"]=inputs
    if (not old.get("failure") and prior.get("mutation_inputs")==inputs
        and set(recorded)==set(trials) and all(n>0 for n in recorded.values())
        and prior.get("mutation_sha256")==checksum(recorded)
        and os.environ.get("FH_FORCE_MUTATIONS")!="1"):
        result["rejected"]=recorded
        result["mutation_reused"]=True
    else:
        result["mutation_reused"]=False
        result["rejected"]={}
        with slot():
            for name,(a,b,code,label) in trials.items():
                result["rejected"][name]=replay(raw.replace(a,b),code,label,True)
    result["mutation_sha256"]=checksum(result["rejected"])
    print("Mutation checks",len(trials),"reused" if result["mutation_reused"] else "executed",flush=True)
