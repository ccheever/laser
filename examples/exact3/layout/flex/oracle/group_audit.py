"""Deterministic samples against the *committed* inputs and answers."""
import csv
import lzma
import os
from pathlib import Path
import shlex
import subprocess
import sys
from workspace import OUT

def audit(name,sources):
    directory=OUT/(name+"-mutations")
    directory.mkdir(exist_ok=True)
    buf=directory/(Path(sources[0]).stem+"-reference.bin")
    buf.write_bytes(lzma.decompress(Path(name,"oracle",name+".xz").read_bytes()))
    cmd=shlex.join(["python3","-B","oracle/group_mutation.py",name,str(buf)])
    if os.environ.get("LANE_ROOT"):
        cmd='. "$LANE_ROOT/lane-env.sh" && '+cmd
    for source in sources:
        path=Path(name,source)
        result=directory/(path.stem+".tsv")
        result.unlink(missing_ok=True)
        p=subprocess.run(["kmutate",path,"--root",".","--run",cmd,"--max","40","--seed","1","--out",result])
        assert p.returncode in (0,1) and result.is_file(),path
        with result.open() as f:
            rows=list(csv.DictReader(f,delimiter="\t"))
        assert len(rows)==40
        print(path,sum(r["result"]=="SURVIVED" for r in rows),"survivors",flush=True)

def summarize(name):
    folder=OUT/(name+"-mutations")
    with open(Path(name,"mutation-survivors.tsv")) as f:
        accepted={tuple(r[k] for k in ("file","line","was","became")) for r in csv.DictReader(f,delimiter="\t") if r["equivalence"]}
    actual=set()
    results=[]
    for source in Path(name,"SOURCES").read_text().splitlines():
        path=Path(name,source)
        lines=path.read_text().splitlines()
        with (folder/(path.stem+".tsv")).open() as f:
            rows=list(csv.DictReader(f,delimiter="\t"))
        assert len(rows)==40
        for row in rows:
            assert row["file"]==str(path) and lines[int(row["line"])-1].strip().startswith(row["source"])
            assert row["result"] in ("refused","SURVIVED")
            key=tuple(row[k] for k in ("file","line","was","became"))
            if row["result"]=="SURVIVED":
                actual.add(key)
            results.append([*key,row["result"]])
    assert actual==accepted,(actual-accepted,accepted-actual)
    with (folder/"kmutate.tsv").open("w") as f:
        w=csv.writer(f,delimiter="\t",lineterminator="\n")
        w.writerow(["file","line","was","became","result"])
        w.writerows(results)
    print(len(results),"seeded",sum(r[-1]=="SURVIVED" for r in results),"equivalent across",len(actual),"distinct keys")


if __name__=="__main__":
    name=sys.argv[1]
    audit(name,sys.argv[2:] or Path(name,"SOURCES").read_text().splitlines())
    if not sys.argv[2:]: summarize(name)
