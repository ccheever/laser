"""Check the exact compilation unit and command inputs for every cached sweep."""
from pathlib import Path
import csv
import json
from sweep import root, snapshot, digest, fragment, compiler_pin
from owner_sweep import owner_inputs

def verify(only=None):
    directory=root/"oracle/sweeps"
    paths,tests=snapshot()
    results={}
    samples=[]
    pending=[]
    for path in sorted(root.glob("*.lsrk")):
        if only and path.stem not in only: continue
        if path.name=="index.lsrk":
            assert path.read_text().strip()=="pub record TeEditIndex:\n\tvalue: u32"
            continue
        result=directory/(path.stem+".tsv")
        meta=json.loads(result.with_suffix(".json").read_bytes())
        assert meta["file"]==path.name and meta["pin"]==compiler_pin()
        assert meta["seed"]==29 and meta["limit"]==40
        assert meta["results"]==digest(result.read_bytes()),path
        if "fast" in meta:
            from owner_fast import receipt
            actual,inputs=receipt(path.stem[:-6])
            assert actual=={k:v for k,v in meta.items() if k!="results"},path
            script="owner_fast.py"
        elif path.stem.endswith("_owner"):
            _,command,inputs=owner_inputs(path.stem[:-6])
            script="owner_sweep.py"
            assert command==meta["command"],path
        else:
            script="sweep.py"
            index=paths.index(path)
            inputs={"prefix":("\n".join(fragment(p) for p in paths[:index])+"\n").encode(),
                    "suffix":("\n"+"\n".join(fragment(p) for p in paths[index+1:])+"\n"+tests).encode(),
                    path.name:path.read_bytes(),"wasm.mjs":(root.parent/"oracle/wasm.mjs").read_bytes()}
        assert digest((root/"oracle"/script).read_bytes())==meta["script"],path
        for key,value in inputs.items():
            assert meta["sha256"][key]==digest(value),(path,key)
        with result.open() as f:
            rows=list(csv.DictReader(f,delimiter="\t"))
        assert 0<len(rows)<=meta["limit"]
        assert all(r["result"] in {"SURVIVED","refused","timeout"} for r in rows),path
        for r in rows:
            assert r["file"]==path.name
            samples.append(["edit/"+path.name]+[r[k] for k in ("line","class","was","became","result","seconds")])
            if r["result"]!="refused":
                pending.append([r[k] for k in ("file","line","was","became","result")])
        timeouts=[int(r["line"]) for r in rows if r["result"]=="timeout"]
        if timeouts:
            assert path.name=="profile_owner.lsrk" and timeouts==[102]
        results[path.name]=dict(seeded=len(rows),timeouts=timeouts,refused=sum(r["result"]=="refused" for r in rows),
                                stamp=str(result.with_suffix(".json").relative_to(root)))
    if not only:
        with (root/"mutation-sample.tsv").open() as f:
            assert list(csv.reader(f,delimiter="\t"))[1:]==samples
        with (root/"mutation-survivors.tsv").open() as f:
            dispositions=list(csv.reader(f,delimiter="\t"))[1:]
        assert [row[:5] for row in dispositions]==pending
        assert all(r[5] in {"refused","equivalent","mixed"} and r[6] for r in dispositions)
        info=json.loads((directory/"edges.json").read_bytes())
        assert info["inputs"]==edge_inputs()
        results["supplemental"]=info["result"]
        from owner_edges import setup
        for tag in ("source","cache","profile"):
            stamp=json.loads((directory/(tag+"_edges.json")).read_bytes())
            _,_,_,expected=setup(tag)
            assert stamp["refused"]==len(expected["changes"])
            expected["refused"]=stamp["refused"]
            assert stamp==json.loads(json.dumps(expected)),tag
            results[tag+"_owner.lsrk"]["supplemental"]=stamp["refused"]
    return results

def edge_inputs():
    paths,_=snapshot()
    checks=[root/"oracle/edges.py",root/"oracle/edges.lsrk",
        root.parent/"oracle/test_report.py",root.parent/"oracle/run.py"]
    return dict(pin=compiler_pin(),source=digest(("\n".join(fragment(p) for p in paths)+"\n").encode()),
                checks={p.name:digest(p.read_bytes()) for p in checks})

if __name__=="__main__":
    import sys
    print(verify(sys.argv[1:]))
