"""Tie targeted mutation results to the exact staged K graph and replay."""
import hashlib
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
from sampling.mutate import targeted as exercise
from sampling.stage import stage
from render import replay
from sweep import digest, inputs


def identity(source, tests):
    files=inputs()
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
            assert data["rejected"]==Path("oracle/seeds.tsv").read_text().splitlines()
            assert len(data["rejection_cases"])==len(data["rejected"])>0
            assert data["passed"]==report["passed"]
            report.update(rejected=data["rejected"],rejection_cases=data["rejection_cases"],
                          targeted_sha256=digest(path))
            print(len(data["rejected"]),"verified targeted rejections",flush=True)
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
        exercise(laser,dest,source,tests,run,data,complete)
        assert data["inputs"]==identity(source,tests)
        Path("oracle/targeted.json").write_text(json.dumps(data,indent=2)+"\n")


if __name__=="__main__":
    record()
