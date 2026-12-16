import csv, hashlib, json, os, subprocess, sys
from pathlib import Path

def identity():
    h=hashlib.sha256()
    paths=[Path(p) for p in Path("order").read_text().splitlines()]
    paths += [Path("order"),Path("oracle/cases.py"),Path("oracle/join.py"),Path("oracle/fast.py"),*sorted(Path("oracle").glob("*.json")),Path("oracle/wasm.js"),Path("oracle/jobs.lsrk")]
    for p in paths:
        h.update(str(p).encode()+b"\0"+p.read_bytes())
    h.update(os.environ["K_PIN"].encode())
    return h.hexdigest()

def sweep(refresh=False):
    sources=sorted(p.name for p in Path(".").glob("*.lsrk"))
    results=[]
    folder=Path("oracle/mutations")
    folder.mkdir(exist_ok=True)
    start=identity()
    for src in sources:
        name=folder/(Path(src).stem+".tsv")
        if refresh:
            env=dict(os.environ,DIST_PEER=str(Path("..").resolve()))
            cmd=["kmutate",src,"--root",".","--max","40","--jobs","2","--timeout","60","--out",name.resolve(),"--run","python3 -B oracle/fast.py"]
            proc=subprocess.run(cmd,env=env)
            if proc.returncode not in (0,1): proc.check_returncode()
        rows=list(csv.DictReader(name.open(),delimiter="\t"))
        assert all(r["file"]==src for r in rows)
        results.extend(rows)
    if refresh:
        assert start==identity()
        (folder/"identity").write_text(start+"\n")
    assert (folder/"identity").read_text().strip()==start,"stale mutation sweep"
    survivors=[r for r in results if r["result"]!="refused"]
    return dict(sha256=start,command="kmutate FILE --root . --max 40 --jobs 2 --timeout 60 --run 'python3 -B oracle/fast.py'",
                seeded=len(results),refused=len(results)-len(survivors),survivors=survivors)

if __name__=="__main__":
    print(sweep(True))
