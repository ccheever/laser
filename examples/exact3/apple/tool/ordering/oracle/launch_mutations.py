"""Sample K faults in the launch fixture code as well as the named seeds."""
import csv, os, subprocess, sys
from pathlib import Path
import fixture
from replay import work

def survey(execute=True):
    result={}
    def key(r):
        return tuple(r[k] for k in ("file","line","was","became"))
    with Path("mutation-survivors.tsv").open() as f:
        allowed={key(r) for r in csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE)
                 if r["file"].startswith("oracle/") and r["reason"]}
    seen=set()
    for unit in ("manifest","options","hooks"):
        name="oracle/"+unit+".lsrk"
        dest=work/("launch-"+unit+".tsv")
        if execute:
            env=os.environ.copy()
            if env.get("AT_SDKROOT"): env["SDKROOT"]=env["AT_SDKROOT"]
            cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ulimit -t 40; python3 -B oracle/launch_mutations.py'
            dest.unlink(missing_ok=True)
            code=subprocess.call(["kmutate",name,"--root",".","--max","4","--jobs","1","--seed","1","--out",str(dest),"--run",cmd],env=env)
            if code not in (0,1): raise RuntimeError("kmutate "+name)
        with dest.open() as file:
            rows=list(csv.DictReader(file,delimiter="\t",quoting=csv.QUOTE_NONE))
        assert len(rows)==4, name
        misses=[r for r in rows if r["result"]!="refused"]
        for row in misses:
            if row["result"]!="SURVIVED" or key(row) not in allowed: raise ValueError(row)
            seen.add(key(row))
        result[name]=dict(attempted=len(rows),refused=len(rows)-len(misses),equivalent=len(misses))
    assert seen==allowed
    return result

if __name__=="__main__":
    root=Path(os.environ["KMUTATE_ROOT"])/"work"
    root.mkdir(exist_ok=True)
    (root/"launch.lsrk").write_text(fixture.assemble(root))
    sys.exit(subprocess.call([os.environ["LASER"],"test","launch.lsrk","--json","--pilot-fuel","50000000"],cwd=root))
