"""Tie targeted mutation results to the exact staged K graph and replay."""
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile
from sampling.mutate import targeted as exercise
from sampling.stage import stage
from render import replay
from sweep import digest, inputs


prior=Path("oracle/sweeps/initial/targeted.json")


def partition(key):
    # target() replaces only the first occurrence in source order.
    old=json.loads(prior.read_text())
    files=Path("sources.order").read_text().splitlines()
    retained={}
    edited=[]
    for seed in Path("oracle/seeds.tsv").read_text().splitlines():
        text=seed.split("\t")[0]
        owner=next(f for f in files if text in Path(f).read_text())
        same=(old["inputs"]["compiler"]==key["compiler"] and
              old["inputs"]["files"][owner]==key["files"][owner])
        if same and seed in old["rejected"]:
            retained[seed]=old["rejection_cases"][old["rejected"].index(seed)]
        else:
            edited.append(seed)
    return retained,edited


def identity(source, tests):
    files=inputs()
    files[str(prior)]=digest(prior)
    files["oracle/seeds.tsv"]=digest(Path("oracle/seeds.tsv"))
    files["oracle/seeded.py"]=digest(Path("oracle/seeded.py"))
    return dict(compiler=os.environ["K_PIN"],files=files,
                replay=hashlib.sha256((source+"\n"+tests).encode()).hexdigest())


def targeted(laser,dest,source,tests,run,report,complete):
    key=identity(source,tests)
    path=Path("oracle/targeted.json")
    if path.exists():
        data=json.loads(path.read_text())
        if data["inputs"]==key:
            retained,edited=partition(key)
            assert data["rejected"]==edited and data["retained"]==retained
            assert len(data["rejection_cases"])==len(edited)
            assert data["passed"]==report["passed"]
            cases={**retained,**dict(zip(edited,data["rejection_cases"]))}
            seeds=Path("oracle/seeds.tsv").read_text().splitlines()
            assert len(cases)==len(seeds)>0
            report.update(rejected=seeds,rejection_cases=[cases[x] for x in seeds],
                          targeted_sha256=digest(path),targeted_rerun=len(edited),
                          targeted_retained=len(retained),prior_sha256=digest(prior))
            print(len(edited),"targeted rejections rerun and",len(retained),"retained",flush=True)
            return
    exercise(laser,dest,source,tests,run,report,complete)


def record():
    sys.path.insert(0,str(Path("../oracle").resolve()))
    from replay_result import complete
    laser=os.environ["LASER"]
    assert "git="+os.environ["K_PIN"] in subprocess.check_output([laser,"--version"],text=True)
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
        dest=Path(tmp)
        source=stage(dest,"replay",{})
        tests=replay()
        (dest/"replay.lsrk").write_text(source+"\n"+tests)
        data=dict(inputs=identity(source,tests),commands=[],passed=tests.count("pub fn test_"))
        def run(*args,expect=True):
            cmd=shlex.join(list(map(str,args))).replace(str(dest),"$BUILD").replace(laser,"$LASER")
            data["commands"].append(cmd)
            p=subprocess.run(args,text=True,capture_output=True)
            if expect and p.returncode:
                raise RuntimeError(cmd+"\n"+p.stderr[-2000:])
            return p
        retained,edited=partition(data["inputs"])
        data["retained"]=retained
        (dest/"oracle").mkdir()
        shutil.copyfile("oracle/wasm.js",dest/"oracle/wasm.js")
        (dest/"oracle/seeds.tsv").write_text("".join(s+"\n" for s in edited))
        root=Path.cwd()
        try:
            os.chdir(dest)
            exercise(laser,dest,source,tests,run,data,complete)
        finally:
            os.chdir(root)
        assert data["inputs"]==identity(source,tests)
        Path("oracle/targeted.json").write_text(json.dumps(data,indent=2)+"\n")


if __name__=="__main__":
    record()
