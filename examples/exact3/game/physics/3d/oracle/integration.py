"""Only replace the two rotation modules. Keep inline Rust tests byte for byte."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

def overlay(game,build):
    work=build/"overlay"
    if work.exists():
        shutil.rmtree(work)
    shutil.copytree(game,work/"game",symlinks=True,ignore=shutil.ignore_patterns("target"))
    for name in ("apple","android","gpu"):
        (work/name).symlink_to(game.parent/name,target_is_directory=True)
    src=work/"game/physics/3d/src"
    adapter=Path("oracle/adapter")
    shutil.copyfile(adapter/"spatial_math.rs",src/"spatial_math.rs")
    tumble=src/"tumble.rs"
    reference=tumble.read_text()
    inline=reference[reference.index("#[cfg(test)]"):]
    tumble.write_text((adapter/"tumble.rs").read_text()+inline)
    for pkg in ("3d","hulls"):
        for f in (work/"game/physics"/pkg/"tests").rglob("*"):
            if f.is_file():
                assert f.read_bytes()==(game.parent/f.relative_to(work)).read_bytes()
    return work/"game"

def run_suite(game,build,patched):
    env=os.environ.copy()
    side="adapted" if patched else "stock"
    cwd=game
    if patched:
        cwd=overlay(game,build)
        env["RUSTFLAGS"]=f"-Ldependency={build} --extern p3_bridge={build}/libp3_bridge.rlib"
        env["RUSTDOCFLAGS"]=env["RUSTFLAGS"]
        env["CARGO_PROFILE_DEV_DEBUG"]="0"
    results={}
    for pkg in ("hulls","3d"):
        command=["cargo","test","--offline","--locked","--no-fail-fast","-p","exact-game-physics-"+pkg,
                 "--","--test-threads=2"]
        log=build/(side+"-"+pkg+".log")
        with log.open("w") as stream:
            proc=subprocess.run(command,cwd=cwd,env=env,stdout=stream,stderr=subprocess.STDOUT)
        text=log.read_text()
        tests=sorted(re.findall(r"^test (.+?) \.\.\. (ok|ignored|FAILED)\b",text,re.M))
        totals=[sum(map(int,re.findall(r"test result: .*? (\d+) "+label,text))) for label in ("passed","failed","ignored")]
        failures=[]
        for name,block in re.findall(r"---- (.*?) stdout ----\n(.*?)(?=\n---- |\nfailures:|\ntest result:)",text,re.S):
            block=re.sub(r"thread '([^']+)' \(\d+\)",r"thread '\1'",block.strip())
            failures.append((name,block))
        print(side,pkg,proc.returncode,totals,flush=True)
        if not totals[0] or len(failures)!=totals[1] or "could not compile" in text:
            print(text[-3500:])
            raise RuntimeError(str(log))
        results[pkg]=dict(command=command,exit=proc.returncode,totals=totals,
            tests_sha256=hashlib.sha256(json.dumps(tests).encode()).hexdigest(),failures=sorted(failures))
    (build/(side+".json")).write_text(json.dumps(results,indent=2)+"\n")
    return results

if __name__=="__main__":
    import sys
    run_suite(Path(os.environ["RUST_TREE"])/"game",Path(os.environ["P3_BUILD"]),sys.argv[1]=="adapted")
