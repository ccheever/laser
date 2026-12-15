"""Repeat the external seeded audit separately from the directed mutations."""
from pathlib import Path
import csv
import os
import re
import subprocess
import tempfile

def survivors():
    with open("mutation-survivors.tsv") as stream:
        rows=list(csv.DictReader(stream,delimiter="\t"))
    assert all(row["reason"] for row in rows)
    return {(r["file"],r["line"],r["was"],r["became"]) for r in rows}

def summarize(files,expired):
    same=survivors()
    seen=set()
    result=[]
    for module,path in files.items():
        with path.open() as stream:
            rows=list(csv.DictReader(stream,delimiter="\t",quoting=csv.QUOTE_NONE))
        folder="shared" if Path("shared",module+".lsrk").exists() else "lead"
        assert len(rows)==40 and all(r["file"]==f"{folder}/{module}.lsrk" for r in rows),path
        assert all(r["result"] in ("SURVIVED","refused") for r in rows),path
        kept=0
        for r in rows:
            if r["result"]=="SURVIVED":
                key=(r["file"],r["line"],r["was"],r["became"])
                assert key in same,("unexplained mutation",key)
                kept+=1
                seen.add(key)
        timeout=expired.get(module,0)
        assert 0<=timeout<=40-kept
        result.append((module,40,40-kept-timeout,timeout,kept))
    assert same==seen,("obsolete survivor explanations",same-seen)
    return result

def run():
    work=Path(tempfile.mkdtemp(dir=os.environ["TMPDIR"],prefix="ct-audit-"))
    print(work,flush=True)
    files={}
    log=work/"timeouts.log"
    for source in sorted([*Path("lead").glob("*.lsrk"),*Path("shared").glob("*.lsrk")]):
        if source.stem.startswith("test_"): continue
        name=source.stem
        assert re.fullmatch("[a-z_]+",name)
        files[name]=work/(name+".tsv")
        env=os.environ.copy()
        if name not in ("frame","frames","sink","surface_arguments"):
            env["CT_MUTATE_WASM"]=str(log)
        else:
            env.pop("CT_MUTATE_WASM",None)
        command='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; '
        command+="python3 oracle/mutant.py "+name
        p=subprocess.run(["kmutate",source,"--root",".","--max","40","--seed","1","--jobs","1",
                          "--run",command,"--out",files[name]],env=env)
        if p.returncode not in (0,1) or not files[name].exists():
            raise RuntimeError(f"no complete result for {name}")
    expired={}
    if log.exists():
        for line in log.read_text().splitlines():
            name=line.split()[0]
            expired[name]=expired.get(name,0)+1
    with (work/"summary.tsv").open("w") as stream:
        w=csv.writer(stream,delimiter="\t",lineterminator="\n")
        w.writerow(["file","seeded","refused","over_budget","equivalent"])
        for row in summarize(files,expired):
            w.writerow(row)
            print(*row)

if __name__=="__main__":
    run()
