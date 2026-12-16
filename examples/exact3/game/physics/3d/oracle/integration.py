"""Only replace the two rotation modules. Keep inline Rust tests byte for byte."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

def copy_workspace(game,work):
    """Keep only the edited crate private. Cargo reads every sibling at the pin."""
    game=game.resolve()
    target=work/"game"
    (target/"physics").mkdir(parents=True)
    for source in (game, game/"physics"):
        for item in source.iterdir():
            dest=target/item.relative_to(game)
            if item.name=="target" or item==game/"physics":
                continue
            if item==game/"physics/3d":
                shutil.copytree(item,dest,symlinks=True,ignore=shutil.ignore_patterns("target"))
            elif item.is_dir():
                dest.symlink_to(item,target_is_directory=True)
            else:
                shutil.copy2(item,dest)
    for name in ("apple","android","gpu"):
        (work/name).symlink_to(game.parent/name,target_is_directory=True)


def overlay(game,build):
    work=build/"overlay"
    if work.exists():
        shutil.rmtree(work)
    copy_workspace(game,work)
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


def summarize(text,commands):
    """Keep target names in the digest. Different targets repeat test names."""
    tests=[]
    rotation=[]
    for line in text.splitlines():
        header=re.match(r"^\s*(?:Running (?:unittests )?|Doc-tests )([^ ]+)",line)
        if header:
            target=header[1]
        test=re.match(r"^test (.+?) \.\.\. (ok|ignored|FAILED)\b",line)
        if test:
            entry=(target,test[1],test[2])
            tests.append(entry)
            if target=="tests/tumble.rs" or test[1].startswith(("tumble::","spatial_math::")):
                rotation.append(entry)
    totals=[sum(map(int,re.findall(r"test result: .*? (\d+) "+label,text)))
            for label in ("passed","failed","ignored")]
    failures=[]
    for name,block in re.findall(r"^---- ([^\n]+) stdout ----\n(.*?)(?=\n---- |\nfailures:|\ntest result:)",text,re.S|re.M):
        block=re.sub(r"thread '([^']+)' \(\d+\)",r"thread '\1'",block.strip())
        failures.append((name,block))
    counted=[sum(test[2]==result for test in tests) for result in ("ok","FAILED","ignored")]
    if not totals[0] or counted!=totals or len(failures)!=totals[1] or "could not compile" in text:
        raise RuntimeError((totals,counted,text[-1500:]))
    return dict(commands=commands,exit=max(c["exit"] for c in commands),totals=totals,
                tests_sha256=hashlib.sha256(json.dumps(sorted(tests)).encode()).hexdigest(),
                rotation=sorted(rotation),failures=sorted(failures))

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
        results[pkg]=summarize(log.read_text(),[dict(command=command,exit=proc.returncode)])
        print(side,pkg,proc.returncode,results[pkg]["totals"],flush=True)
    (build/(side+".json")).write_text(json.dumps(results,indent=2)+"\n")
    return results

if __name__=="__main__":
    import sys
    run_suite(Path(os.environ["RUST_TREE"])/"game",Path(os.environ["P3_BUILD"]),sys.argv[1]=="adapted")
