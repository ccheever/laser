"""Run native owner protocol faults with the generated host binding."""
import re
from sweep import *

def owner_inputs(tag):
    name=tag+"_owner.lsrk"
    if tag=="source":
        paths=[root.parent/p for p in plan["support"] if p not in plan["driver_support"]+plan["profile_support"]]+members("edit")
    else:
        prefix=["shared.lsrk"]+(["edit/edit.lsrk"] if tag=="cache" else [])
        paths=[root.parent/p for p in prefix+plan["driver_support" if tag=="cache" else "profile_support"]]+[root.parent/"shared"/("shape_wait.lsrk" if tag=="cache" else "safety.lsrk")]
    source="\n".join(fragment(p) for p in paths)
    prefix=re.sub(r"^@export_abi\n","",source,flags=re.M).replace("pub fn ","fn ")+"\n"
    command=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
        f'sed "/^from /d" {name} > body && cat prefix body > unit.lsrk && "$LASER" build unit.lsrk --owner TeEdit{tag.title()} '
        '--lean --release --emit-abi unit --static-lib libunit.a && '
        'rustc --edition 2021 -L native=. -l static=unit probe.rs -o probe && ./probe')
    return name,command,{"prefix":prefix.encode(),name:(root/name).read_bytes(),
        "probe.rs":(root/"oracle/owners"/(tag+".rs")).read_bytes()}

def owner_sweep(tag):
    name,command,inputs=owner_inputs(tag)
    dest=scratch/("sweep_"+tag+"_owner")
    dest.mkdir(exist_ok=True)
    for k,v in inputs.items(): (dest/k).write_bytes(v)
    out=root/"oracle/sweeps"
    result=out/(tag+"_owner.tsv")
    args=["kmutate",name,"--root",".","--run",command,"--seed","29","--max","40","--jobs","2","--timeout","60","--out",str(result)]
    if result.exists(): result.unlink()
    proc=subprocess.run(args,cwd=dest)
    if not result.exists(): raise RuntimeError(proc.returncode)
    info=dict(file=name,pin=compiler_pin(),seed=29,limit=40,command=command,
        sha256={k:digest(v) for k,v in inputs.items()},script=digest(Path(__file__).read_bytes()),results=digest(result.read_bytes()))
    result.with_suffix(".json").write_text(json.dumps(info,indent=2)+"\n")
if __name__=="__main__":
    for tag in sys.argv[1:]: owner_sweep(tag)
