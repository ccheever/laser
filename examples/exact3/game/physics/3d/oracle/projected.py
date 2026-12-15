"""Install projections in a disposable game workspace and run original tests."""
from pathlib import Path
import os, shutil, subprocess, sys, json, hashlib
sys.path.insert(0,"oracle")
from integration import summarize
group=sys.argv[1]
sys.path.insert(0,group+"/oracle")
import project
from project import install, suites

game=Path(os.environ["RUST_TREE"])/"game"
build=Path(os.environ["P3_BUILD"])
work=build/"integrated"
if work.exists(): shutil.rmtree(work)
shutil.copytree(game,work/"game",symlinks=True,ignore=shutil.ignore_patterns("target"))
for name in ("apple","android","gpu"):
    (work/name).symlink_to(game.parent/name,target_is_directory=True)
crate=work/"game/physics/3d"
install(crate/"src")
for pkg in ("3d","hulls"):
    for p in (work/"game/physics"/pkg/"tests").rglob("*"):
        if p.is_file(): assert p.read_bytes()==(game.parent/p.relative_to(work)).read_bytes()

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
flags=f"-Ldependency={build} --extern group_bridge={build}/libgroup_bridge.rlib"
env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,CARGO_PROFILE_DEV_DEBUG="0")
results={}
data=dict(exact3=os.environ["EXACT3_PIN"],compiler=os.getenv("K_PIN") or os.environ["LASER_PIN"],
          adapter={str(p):digest(p) for provider in [group,*getattr(project,"projections",())]
                   for p in sorted(Path(provider+"/oracle/adapter").glob("*.rs"))},
          bindings=digest(build/("abi/"+group+".rs")),source=digest(build/(group+".lsrk")),
          object=digest(build/"group.o"),results=results)
for label,pkg,args in suites:
    stock=label.startswith("stock-")
    cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p","exact-game-physics-"+pkg,*args]
    log=build/(group+"-"+label+".log")
    settings=getattr(project,"suite_env",{}).get(label,{})
    with log.open("w") as out:
        proc=subprocess.run(cmd,env=None if stock else {**env,**settings},cwd=game if stock else work/"game",stdout=out,stderr=subprocess.STDOUT)
    results[label]=summarize(log.read_text(),[dict(command=cmd,exit=proc.returncode)])
    if settings:
        results[label]["environment"]={k:dict(count=len(v.split(",")),sha256=hashlib.sha256(v.encode()).hexdigest()) for k,v in settings.items()}
    print(label,proc.returncode,results[label]["totals"],flush=True)
    if stock:
        current=results[label.removeprefix("stock-")]
        data.setdefault("stock_agrees",{})[label]=all(current[key]==results[label][key] for key in ("tests_sha256","totals","failures"))
    (build/"integration.json").write_text(json.dumps(data,indent=2)+"\n")
Path(group,"integration.json").write_bytes((build/"integration.json").read_bytes())
sys.exit(int(any(r["exit"] for r in results.values()) or not all(data.get("stock_agrees",{}).values())))
