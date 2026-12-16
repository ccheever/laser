"""Run from style. Use the unchanged joined providers with a fresh group copy."""
import hashlib, os, runpy, subprocess, sys, json, shutil
from pathlib import Path

here=Path("roles/oracle")
group=here.parent if here.exists() else Path(".")
files=(group/"SOURCES.txt").read_text().splitlines()

def inputs():
    runner=runpy.run_path(str(here/"run.py"))
    body=runner["code"]()
    main="\n".join((group/p).read_text() for p in files)+"\n"
    assert body.endswith(main)
    return body[:-len(main)],runner["tests"]()

def identity():
    prefix,tests=inputs()
    contents={"providers":prefix.encode(),"tests":tests.encode(),"compiler":os.environ["LASER_PIN"].encode()}
    for p in [*(group/f for f in files), *here.glob("*.lsrk"),here/"vectors.txt",here/"sweep.py",
              here/"run.py",here/"provider.py",group/"SOURCES.txt",Path("oracle/focus.py"),Path("oracle/wasm.mjs")]:
        contents[str(p)]=p.read_bytes()
    return {k:hashlib.sha256(v).hexdigest() for k,v in contents.items()}

def sweep():
    scratch=Path(os.environ["CARGO_TARGET_DIR"])/"sweep"
    scratch.mkdir(exist_ok=True)
    prefix,tests=inputs()
    (scratch/"prefix").write_text(prefix)
    (scratch/"tests").write_text(tests)
    shutil.copy("oracle/wasm.mjs",scratch)
    env=dict(os.environ,KS_SWEEP=str(scratch))
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/sweep.py --one'
    stamp=identity()
    for name in sys.argv[1:] or files:
        assert name in files
        out=scratch/(name+".tsv")
        out.unlink(missing_ok=True)
        args=["kmutate",str(group/name),"--root","roles","--max","40","--jobs","2","--run",cmd,"--out",str(out)]
        print(name,flush=True)
        result=subprocess.run(args,env=env)
        assert result.returncode in (0,1) and out.exists() and identity()==stamp
        (scratch/(name+".json")).write_text(json.dumps(stamp,indent=2))
        print(out.read_text()[:350],flush=True)

def one():
    work=Path(os.environ["KS_SWEEP"])
    main="\n".join(Path(p).read_text() for p in Path("SOURCES.txt").read_text().splitlines())
    Path("test.lsrk").write_text((work/"prefix").read_text()+main+"\n"+(work/"tests").read_text())
    subprocess.run([os.environ["LASER"],"build","test.lsrk","--lean","--target=wasm32","-o","result.wasm","--json"],check=True)
    subprocess.run(["node",work/"wasm.mjs","result.wasm"],check=True)

if __name__=="__main__":
    if sys.argv[1:]==["--one"]: one()
    else: sweep()
