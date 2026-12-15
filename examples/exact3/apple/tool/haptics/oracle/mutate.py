"""Use the same committed outputs for the independent single-fault builds."""
from pathlib import Path
import os, re, json, sys, shutil, subprocess as sp

def inputs():
    from check import test_source
    source="\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
    vectors=list(map(json.loads,Path("oracle/vectors.jsonl").read_text().splitlines()))
    tests=test_source(vectors)
    return source,tests

def one():
    source,tests=inputs()
    if len(sys.argv)>2 and sys.argv[2]=="ahap":
        from precision import precision_tests
        from check import lit
        tests+=precision_tests(lit)
    if len(sys.argv)>2 and sys.argv[2]=="value":
        from typed import typed_tests
        from check import lit
        tests+=typed_tests(list(map(json.loads,Path("oracle/vectors.jsonl").read_text().splitlines())),lit)
    for path in Path("vendor/base").glob("*.lsrk"): shutil.copyfile(path,path.name)
    Path("fault.lsrk").write_text(source+tests)
    sp.run([os.environ["LASER"],"build","fault.lsrk","--target=wasm32","--lean","--release","-o","test.wasm"],check=True)
    sp.run(["node","oracle/wasm.js","test.wasm",str(tests.count("pub fn test_"))],check=True)

def audit(work,run,names):
    results={}
    for name in names:
        path=work/(name+".tsv")
        cmd="if [ -f \"$LANE_ROOT/lane-env.sh\" ]; then . \"$LANE_ROOT/lane-env.sh\"; fi; python3 -B oracle/mutate.py one"+(" "+name if name in ("value","ahap") else "")
        log,row=run(["kmutate",name+".lsrk","--root",".","--max","4","--seed","41","--run",cmd,"--out",path],name+"_km",Path.cwd(),None)
        print(name,log[-480:],flush=True)
        stats=re.search(r"(\d+) seeded, (\d+) refused, (\d+) timed out, (\d+) SURVIVED",log)
        if not stats: raise RuntimeError(log[-1000:])
        row.update(zip(("seeded","refused","timeout","survived"),map(int,stats.groups())))
        if row["survived"] or row["timeout"]: row["findings"]=path.read_text().splitlines()[1:]
        results[name]=row
    return results

if __name__=="__main__":
    if sys.argv[1]=="one": one()
    else:
        from check import work,run
        os.environ["TMPDIR"]=str(work)
        audit(work,run,sys.argv[1:])

def explicit(work,run):
    source,tests=inputs()
    changes=[
        ("quoted comma","if not escaped and c==34","if escaped and c==34"),
        ("audio flag","result[0]=1","result[0]=0"),
        ("HapticContinuous ceiling","duration>30.0","duration>=30.0"),
        ("finite time","start>=0.0","start>0.0"),
        ("automation order","previous>time","previous>=time"),
        ("parameter family","AudioVolume AudioPan AudioPitch","AudioVolume Missing AudioPitch"),
        ("null","val.tag!=8 and val.tag!=12","val.tag!=8 and val.tag!=12 and val.tag!=7"),
        ("alias","if id==1: id=3","if id==1: id=2"),
        ("unsafe path","x==92 or x==58","x==92 or x==59"),
        ("duplicate cue","if cues[id]!=0","if cues[id]==0"),
        ("staging","job[3]=q-p-4","job[3]=q-p-3"),
        ("native link","if not actions and not native","if not actions or not native"),
        ("source","HapticCommands.swift","WrongCommands.swift"),
        ("press hook","host.syncPressFeedback","host.skipPressFeedback"),
        ("worker","if worker: return 3","if worker: return 1"),
        ("admission","if answered<4","if answered<3"),
        ("manifest",'key: b"haptics"','key: b"taps"')
    ]
    for name,a,b in changes:
        assert a in source,a
        (work/"seed.lsrk").write_text(source.replace(a,b,1)+tests)
        run([os.environ["LASER"],"build","seed.lsrk","--target=wasm32","--lean","--release","-o","seed.wasm"],"seed_build")
        log,row=run(["node",Path("oracle/wasm.js").resolve(),"seed.wasm",str(tests.count("pub fn test_"))],"seed_run",work,False)
        failed=re.search(r"Error: (laser_test_\w+)",log)
        if not failed: raise RuntimeError(log[-900:])
        row.update(mutation=name,refused_by=failed[1])
    print("Explicit seeds refused",len(changes),flush=True)

def fingerprint(name):
    import hashlib, inspect
    from check import case,lit,test_source
    h=hashlib.sha256()
    for path in [name+".lsrk","oracle/vectors.jsonl","oracle/private.lsrk","oracle/wasm.js"]:
        h.update(Path(path).read_bytes())
    for fn in [case,lit,test_source]:
        h.update(inspect.getsource(fn).encode())
    if name=="ahap":
        for path in ["oracle/precision.py","oracle/precision.jsonl"]:
            h.update(Path(path).read_bytes())
    if name=="value":
        for path in ["oracle/typed.py","oracle/value_checks.lsrk"]:
            h.update(Path(path).read_bytes())
    return h.hexdigest()

def retained_audit(work,run,evidence,names):
    path=Path("oracle/mutations.json")
    previous=json.loads(path.read_text())
    results={}
    for name in names:
        key=fingerprint(name)
        row=previous.get(name,{})
        if row.get("sha256")==key and row.get("compiler_pin") and row["seeded"]==row["refused"] and not row["timeout"] and not row["survived"] and row["exit"]==0:
            evidence["checks"].append(dict(row,retained=True))
            print("Retained",name,row["refused"],row["compiler_pin"],flush=True)
        else:
            row=audit(work,run,[name])[name]
            row.update(sha256=key,compiler_pin=evidence["compiler_pin"])
            if not row["exit"] and not row["timeout"] and not row["survived"]:
                previous[name]=row
                path.write_text(json.dumps(previous,indent=2,sort_keys=True)+"\n")
        results[name]=row
    return results
