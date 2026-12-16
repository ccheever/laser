"""Reuse only the sweep of these exact replay and implementation bytes."""
from pathlib import Path
import csv,hashlib,json,os,subprocess

out=Path("oracle/sweeps")
manifest=out/"manifest.json"
files=Path("order").read_text().splitlines()
command="python3 -B oracle/fault.py"
def identity():
    sources=[Path(f) for f in files]+list(Path("vendor/base").glob("*.lsrk"))
    sources+=list(map(Path,["order","oracle/fault.py","oracle/vectors.py","oracle/replay.py",
        "oracle/probe.cjs","oracle/state.lsrk","oracle/index.lsrk","oracle/substitutes.jsonl","oracle/extra.jsonl"]))
    sources+=list(map(Path,["../types.lsrk","../shared/tree_digest.lsrk","../policy/lookup.lsrk"]))
    return dict(compiler=os.environ["K_PIN"],sha256={str(f):hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(sources)})

def run():
    info=identity()
    cache=json.loads(manifest.read_text()) if manifest.exists() else {}
    if cache.get("inputs")!=info: cache=dict(inputs=info,results={})
    n=0
    for name in files:
        if name=="word.lsrk": continue  # Unicode data, verified by exhaustive regeneration
        tsv=out/(Path(name).stem+".tsv")
        extra={}
        runner=command
        if name=="index.lsrk":
            runner="python3 -B oracle/boundary.py"
            extra={f:hashlib.sha256(Path(f).read_bytes()).hexdigest() for f in ["oracle/boundary.py","oracle/boundary.c"]}
        cmd=["kmutate",name,"--root",".","--run",runner,"--max","4","--jobs","1","--timeout","1200" if extra else "300","--out",str(tsv)]
        if not (name in cache["results"] and cache["results"][name]["command"]==cmd and tsv.exists()
            and cache["results"][name].get("additional",{})==extra and cache["results"][name]["sha256"]==hashlib.sha256(tsv.read_bytes()).hexdigest()):
            subprocess.run(cmd,check=True,env=dict(os.environ,CHECKS_LOOP=str(Path('..').resolve())))
        rows=list(csv.DictReader(tsv.open(),delimiter="\t"))
        bad=[row for row in rows if row["result"]!="refused"]
        assert rows and not bad, (name,bad)
        n+=len(rows)
        cache["results"][name]=dict(command=cmd,sha256=hashlib.sha256(tsv.read_bytes()).hexdigest(),refused=len(rows))
        if extra: cache["results"][name]["additional"]=extra
        assert identity()==info
        if not manifest.exists() or json.loads(manifest.read_text())!=cache:
            manifest.write_text(json.dumps(cache,indent=2)+"\n")
    return dict(files=len(cache["results"]),refused=n,manifest=str(manifest))

if __name__=="__main__":print(run())
