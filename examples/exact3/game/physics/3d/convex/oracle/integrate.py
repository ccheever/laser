"""Install projections in a disposable game workspace and run original tests."""
from pathlib import Path
import os, shutil, subprocess, sys, json, hashlib
sys.path.insert(0,"oracle")
from integration import summarize
from project import install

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
          adapter={str(p):digest(p) for p in sorted(Path("convex/oracle/adapter").glob("*.rs"))},
          bindings=digest(build/"abi/convex.rs"),source=digest(build/"convex.lsrk"),
          object=digest(build/"group.o"),results=results)
for label,pkg,args in [
    ("face","3d",["--lib","--","--include-ignored","--test-threads=1","geometry::poly::face_preference_tests::"]),
    ("geometry","3d",["--test","geometry","--test","point_hull","--test","prism","--","--include-ignored","--test-threads=1"]),
    ("hulls","hulls",["--","--test-threads=1"]),
    ("corpus","3d",["--lib","--","--test-threads=1","geometry_corpus::"])]:
    cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p","exact-game-physics-"+pkg,*args]
    log=build/("convex-"+label+".log")
    with log.open("w") as out:
        proc=subprocess.run(cmd,env=env,cwd=work/"game",stdout=out,stderr=subprocess.STDOUT)
    results[label]=summarize(log.read_text(),[dict(command=cmd,exit=proc.returncode)])
    print(label,proc.returncode,results[label]["totals"],flush=True)
    (build/"integration.json").write_text(json.dumps(data,indent=2)+"\n")
sys.exit(int(any(r["exit"] for r in results.values())))
