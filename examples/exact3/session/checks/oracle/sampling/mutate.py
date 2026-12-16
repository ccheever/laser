"""Replay frozen vectors before any expensive differential or integration work."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def fast(laser, path, run):
    wasm=path.with_suffix(".wasm")
    run(laser,"build",path,"--lean","--dev","--target=wasm32","-o",wasm)
    return run("node","oracle/wasm.js",wasm,expect=False)


def targeted(laser, dest, source, tests, run, report, complete):
    # Demonstrate that the same fast command passes before editing any code.
    clean=fast(laser,dest/"replay.lsrk",run)
    assert clean.returncode==0 and int(clean.stdout)==report["passed"]
    report["rejected"]=[]
    report["rejection_cases"]=[]
    for i,mutation in enumerate(Path("oracle/seeds.tsv").read_text().splitlines()):
        old,new=mutation.split("\t")
        assert old in source,old
        path=dest/f"mutant_{i}.lsrk"
        path.write_text(source.replace(old,new,1)+"\n"+tests)
        p=fast(laser,path,run)
        if p.returncode and "Error: laser_test_ses_" in p.stderr:
            case=p.stderr.split("Error: laser_test_ses_")[1].split()[0]
            report["rejection_cases"].append(case)
        else:
            p=run(laser,"test",path,"--json",expect=False)
            assert p.returncode==1 and complete(json.loads(p.stdout),path)["failed"]>0, (mutation,p.stdout[:300])
            report["rejection_cases"].append("laser test")
        report["rejected"].append(mutation)
        print("refused",i+1,old,flush=True)


def trial():
    from stage import stage
    from render import replay
    def run(*args,expect=True):
        return subprocess.run(args,check=expect,text=True,capture_output=True)
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as d:
        dest=Path(d)
        source=stage(dest,"replay",{})
        tests=replay()
        path=dest/"trial.lsrk"
        path.write_text(source+"\n"+tests)
        p=fast(os.environ["LASER"],path,run)
        if p.returncode:
            print(p.stderr,file=sys.stderr)
            raise SystemExit(1)
        assert int(p.stdout)==tests.count("pub fn test_")


if __name__=="__main__":
    trial()
