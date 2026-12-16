"""Run kmutate on a private wire copy with the recorded Rust replay."""
from pathlib import Path
import hashlib, json, os, runpy, subprocess, sys

here=Path(__file__).resolve().parent
if "KMUTATE_ROOT" in os.environ:
    folder=Path(os.environ["KMUTATE_ROOT"])
    path=folder/"sweep.lsrk"
    base=Path(os.environ["KS_SWEEP_INPUT"])
    before=(base/"original").read_text()
    after=(folder/os.environ["KS_SWEEP_FILE"]).read_text()
    after="\n".join(x for x in after.split("\n") if not x.startswith("from "))
    path.write_text((base/"replay").read_text().replace(before,after))
    os.execv(os.environ["LASER"],[os.environ["LASER"],"test",str(path),"--json"])

os.chdir(here.parents[1])
impl=runpy.run_path(str(here/"run.py"))
body=impl["code"]()
fixture=impl["tests"]()
work=Path(os.environ["CARGO_TARGET_DIR"])/"wire_sweep"
work.mkdir(exist_ok=True,parents=True)
inputs=os.environ.get("KS_SWEEP_UNITS","").split() or (here.parent/"SOURCES.txt").read_text().splitlines()
from fingerprint import inputs as fingerprint
key = fingerprint(body,fixture)
for name in inputs:
    src=here.parent/name
    original='\n'.join(x for x in src.read_text().split('\n') if not x.startswith('from '))
    assert body.count(original)==1,name
    (work/"original").write_text(original)
    (work/"replay").write_text(body+fixture)
    (work/(name+".tsv")).unlink(missing_ok=True)
    cmd=["kmutate",name,"--root",".","--jobs","2","--max","40","--run","python3 -B oracle/sweep.py","--out",str(work/(name+".tsv"))]
    env=dict(os.environ,KS_SWEEP_INPUT=str(work),KS_SWEEP_FILE=name)
    ret=subprocess.run(cmd,cwd=here.parent,env=env)
    print(name,ret.returncode,flush=True)
    if ret.returncode and not (work/(name+".tsv")).exists():sys.exit(ret.returncode)
    (work/(name+".json")).write_text(json.dumps(key,indent=2)+"\n")
