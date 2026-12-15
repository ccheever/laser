from pathlib import Path
import csv,hashlib,os,subprocess
from replay import work,run

def base():
    snapshots=Path("../../../base/snapshot")
    if not snapshots.is_dir() and os.getenv("LANE_ROOT"):
        snapshots=Path(os.environ["LANE_ROOT"])/"laser/examples/exact3/base/snapshot"
    result={}
    for p in sorted(Path("vendor/base").glob("*.lsrk")):
        versions=[v for v in sorted(snapshots.glob("[0-9]*")) if v.is_dir()]
        matches=[v.name for v in versions if (v/p.name).exists() and (v/p.name).read_bytes()==p.read_bytes()]
        if not matches or matches[-1]!=versions[-1].name: raise ValueError(f"{p} matches {matches}")
        result[p.name]=matches
        print(p,matches)
    return result

def debug():
    run("rustc","-O","--edition=2021",Path("oracle/debug.rs").resolve(),"-o","debug_table")
    raw=run("./debug_table")
    data=bytearray()
    for line in raw.splitlines():
        point,mask=map(int,line.split())
        assert mask in (0,3)
        data.extend(point.to_bytes(3,"little"))
    expected='b"'+''.join('\\x%02x'%b for b in data)+'"'
    assert Path("escape.lsrk").read_text().split("=")[1].strip()==expected
    return len(data)//3

def survey(execute=True):
    def read(path):
        with path.open() as f:
            return list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))
    def key(row):
        return tuple(row[k] for k in ("file","line","was","became"))
    files=[Path(p).stem for p in Path("order").read_text().splitlines() if not p.startswith("vendor/")]
    if execute:
        for file in files: (work/(file+".tsv")).unlink(missing_ok=True)
        subprocess.run(["bash","oracle/mutate.sh",*files],check=True)
    allowed={key(row) for row in read(Path("mutation-survivors.tsv")) if row["reason"] and not row["file"].startswith("oracle/")}
    seen=set()
    result={}
    for file in files:
        rows=read(work/(file+".tsv"))
        assert len(rows)==(0 if file=="escape" else 12),file
        refused=0
        for row in rows:
            if row["result"]=="refused": refused+=1
            elif row["result"]=="SURVIVED" and key(row) in allowed: seen.add(key(row))
            else: raise ValueError(row)
        result[file]=dict(attempted=len(rows),refused=refused,equivalent=len(rows)-refused)
    assert allowed==seen
    return result
