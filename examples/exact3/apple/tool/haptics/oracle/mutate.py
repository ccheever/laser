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
    from check import work,lit
    from precision import precision_tests
    from typed import typed_tests
    source,tests=inputs()
    tests+=typed_tests(list(map(json.loads,Path("oracle/vectors.jsonl").read_text().splitlines())),lit)
    tests+=precision_tests(lit)
    for path in Path("vendor/base").glob("*.lsrk"): shutil.copyfile(path,path.name)
    Path("fault.lsrk").write_text(source+tests)
    sp.run([os.environ["LASER"],"build","fault.lsrk","--target=wasm32","--lean","--dev","-o","test.wasm"],check=True)
    sp.run(["node","oracle/wasm.js","test.wasm",str(tests.count("pub fn test_")),work],check=True)

def audit(work,run,names):
    import csv
    results={}
    allowed={}
    explanations=Path("mutation-survivors.tsv")
    if explanations.exists():
        with explanations.open() as f:
            for row in csv.reader(f,delimiter="\t"):
                if row[0]!="file":
                    assert len(row)==5 and row[-1].strip()
                    allowed[tuple(row[:4])]=row[-1]
    os.environ["TMPDIR"]=str(work)
    for name in names:
        path=work/(name+".tsv")
        cmd='if [ -n "$CHECK_SHELL_ENV" ]; then . "$CHECK_SHELL_ENV"; fi; python3 -B oracle/mutate.py one'
        log,row=run(["kmutate",name+".lsrk","--root",".","--seed","41","--jobs","2","--timeout","60","--run",cmd,"--out",path],name+"_km",Path.cwd(),None)
        print(name,log[-1400:],flush=True)
        stats=re.search(r"(\d+) seeded, (\d+) refused, (\d+) timed out, (\d+) SURVIVED",log)
        if not stats: raise RuntimeError(log[-1000:])
        row.update(zip(("seeded","refused","timeout","survived"),map(int,stats.groups())))
        assert row["exit"]==int(bool(row["survived"])) and row["seeded"]==row["refused"]+row["timeout"]+row["survived"]
        row.update(compiler_pin=os.environ["K_PIN"],unexplained=0)
        with path.open() as f:
            for fault in csv.DictReader(f,delimiter="\t"):
                if fault["result"]=="refused": continue
                key=tuple(fault[k] for k in ("file","line","was","became"))
                reason=allowed.get(key)
                row.setdefault("findings",[]).append(dict(fault,reason=reason))
                if not reason: row["unexplained"]+=1
        results[name]=row
    return results

if __name__=="__main__":
    if sys.argv[1]=="one": one()
    else:
        from check import work,run
        audit(work,run,sys.argv[1:])

def explicit(work,run):
    source,tests=inputs()
    changes=[
        ("A rounded duration","f64_to_f32(duration)>0.0","duration>0.0"),
        ("B file order","base_compare(a: name, b: log.tail(old.name).take(old.size))","base_compare(a: log.tail(old.name).take(old.size), b: name)"),
        ("C custom loop","if t.at(looping).tag==8 and not positive:","if false:"),
        ("D leading newline","for i in 0..<offset:","for i in 1..<offset:"),
        ("E form feed"," or c==12 or c==13"," or c==13"),
        ("F unsigned time","i64_to_f64(as_i64((bits>>1)|(bits&1)))*2.0","i64_to_f64(as_i64(bits))"),
        ("H shortest waveform","name.len<8","name.len<10"),
        ("I two keys","k==item.next or t.at(k+1).next!=item.next","k==item.next"),
        ("binary search end","while lo<hi:","while lo<=hi:"),
        ("escape interval",r'AT_HAPTICS_ESCAPES: Slice[u8]=b"\x01',r'AT_HAPTICS_ESCAPES: Slice[u8]=b"\x02'),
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
        log,row=run(["node",Path("oracle/wasm.js").resolve(),"seed.wasm",str(tests.count("pub fn test_")),str(work)],"seed_run",work,False)
        failed=re.search(r"Error: (laser_test_\w+)",log)
        if not failed: raise RuntimeError(log[-900:])
        if name[1]==" ":
            assert re.match(r"laser_test_(ahap|select|manifest)_\d+$",failed[1]),failed[1]
        row.update(mutation=name,refused_by=failed[1])
    print("Explicit seeds refused",len(changes),flush=True)
