"""Replay only committed vectors. Run from the group root with TMPDIR set."""
from pathlib import Path
import hashlib, json, os, runpy, shutil, subprocess, sys
root=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(root.parent/"oracle"))
from run import compiler_pin, scratch
from groups import fragment, members
import section

section.folder=root/"oracle"
plan=runpy.run_path(str(section.folder/"stage.py"))

def snapshot():
    for name in plan["probes"]:
        shutil.copyfile(section.folder/"vectors"/(name+".bin"),scratch/(name+".bin"))
    tests, _, _=section.replay(plan)
    paths=[root.parent/p for p in plan["support"]]+members("edit")
    return paths, tests

def sweep(path, count):
    paths, tests=snapshot()
    dest=scratch/("sweep_"+path.stem)
    dest.mkdir(exist_ok=True)
    index=paths.index(path)
    (dest/"prefix").write_text("\n".join(fragment(p) for p in paths[:index])+"\n")
    (dest/"suffix").write_text("\n"+"\n".join(fragment(p) for p in paths[index+1:])+"\n"+tests)
    shutil.copyfile(path,dest/path.name)
    shutil.copyfile(root.parent/"oracle/wasm.mjs",dest/"wasm.mjs")
    command=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
             f"""sed '/^from /d' {path.name} > body && cat prefix body suffix > mutation.lsrk && """
             '"$LASER" build mutation.lsrk --release --lean --target=wasm32 -o replay.wasm && python3 -c \'import subprocess;subprocess.run(["node","wasm.mjs"],timeout=10,check=True)\'')
    out=root/"oracle"/"sweeps"
    out.mkdir(exist_ok=True)
    result=out/(path.stem+".tsv")
    args=["kmutate",path.name,"--root",".","--run",command,"--seed","29","--max",str(count),"--jobs","2","--timeout","75","--out",str(result)]
    if result.exists(): result.unlink()
    proc=subprocess.run(args,cwd=dest)
    if not result.exists(): raise RuntimeError(proc.returncode)
    stamp(out,path,dest,command,result,count)

    print(path.name,result.read_text()[-800:],flush=True)

def digest(data):
    return hashlib.sha256(data).hexdigest()

def stamp(out,path,dest,command,result,count):
    info=dict(file=path.name,pin=compiler_pin(),seed=29,limit=count,command=command,
        sha256={k:digest((dest/k).read_bytes()) for k in ("prefix","suffix",path.name,"wasm.mjs")},
        script=digest(Path(__file__).read_bytes()),results=digest(result.read_bytes()))
    (out/(path.stem+".json")).write_text(json.dumps(info,indent=2)+"\n")

if __name__=="__main__":
    for name in sys.argv[1:]:
        sweep(root/name,40)
