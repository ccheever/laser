"""Resample changed input sets only, in kmutate scratch copies."""
import csv,os,subprocess
from pathlib import Path
import provenance

def commands(name):
    if name in ("stream","admit","admission","text"):
        driver="stream_mutate" if name in ("stream","admit") else "quick"
        cmd=f"python3 -B oracle/{driver}.py "
        return cmd+name,cmd+"all"
    fixture=name+".lsrk" in Path("fixture.order").read_text().split()
    group="fixture" if fixture else "judge"
    if name in ("wide","sessions","pages","evidence","chunks","wire_pages"):
        group=name
    cmd="python3 -B oracle/mutate.py "
    fast=cmd+group if group!="judge" else "python3 -B oracle/quick.py text"
    return fast,cmd+group

def sweep(work):
    state=provenance.verify(os.environ["K_PIN"])
    if state["current"]:
        print("All recorded input sets are current.")
        return
    out=work/"sweep"
    out.mkdir(exist_ok=True)
    for name in state["stale"]:
        path=out/(name+".tsv")
        path.unlink(missing_ok=True)
        fast,full=commands(Path(name).stem)
        command=["kmutate",name,"--seed","17","--max","40","--root",".","--jobs","2",
                 "--timeout","90","--fast",fast,"--run",full,"--out",str(path)]
        proc=subprocess.run(command)
        if not path.exists(): proc.check_returncode()
        with path.open() as f:
            rows=list(csv.DictReader(f,delimiter="\t"))
        assert 0<len(rows)<=40 and all(row["file"]==name for row in rows)
        print(name,len(rows),"samples. Review all survivors and timeouts in",path)
