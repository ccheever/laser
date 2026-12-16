"""Recreate only the immutable K inputs read by each mutation command."""
import csv
from hashlib import sha256
import os
from pathlib import Path
import shutil
import sys

suites = {
    "cell": ("gm_pacing_store", ("gm_test_cell",)),
    "jobs": ("gm_pacing_jobs", ("gm_test_job","gm_test_plan","gm_pacing_control")),
    "device": ("gm_pacing_device", ("gm_pacing_access","gm_pacing_quarantine","gm_test_handoff")),
    "slot": ("gm_pacing", ("gm_test_slot","gm_test_limit","gm_test_rate","gm_pacing_latency","gm_pacing_matches")),
    "owner": ("gm_pacing_owner", ("gm_test_slot","gm_test_limit","gm_test_take","gm_test_detach",
                                 "gm_pacing_alive","gm_link_retire","gm_pacing_start","gm_pacing_state",
                                 "gm_pacing_capacity","gm_pacing_wait")),
}
providers = {
    "cell":["gm_pacing_store","shared"],
    "jobs":["gm_pacing_jobs","shared","rows"],
    "device":["gm_pacing_device"],
    "slot":["gm_pacing","gm_pacing_owner","gm_visitors","rows","shared"],
}
providers["owner"]=providers["slot"]
table=Path("oracle/sweeps")

def cases(key,expr):
    if key in ("slot","owner"):
        pieces=[Path("oracle/"+name+"replay.lsrk").read_text() for name in ("","owner_","limits_")]
        lines=sorted("\n".join(pieces).splitlines(), key=lambda line:not line.startswith("from "))
        source="\n".join(lines)+"\n"
    else:
        source=Path("oracle/"+key+"_replay.lsrk").read_text()
    if key=="device":
        # Preserve the original test names from the device-only sweep.
        for i,e in enumerate(expr,120):
            source+=f"\npub fn test_gm_device_{i}() -> bool:\n\tfacets fuel\n\treturn {e}\n"
    else:
        for i in range(0,len(expr),8):
            source+=f"\npub fn test_gm_pacing_{key}_{i}() -> bool:\n\tfacets fuel\n"
            for e in expr[i:i+8]:source+=f"\tif not ({e}): return false\n"
            source+="\treturn true\n"
    if key in ("slot","owner"):
        # K refuses an import unused by the selected vectors.
        lines=source.splitlines()
        for i,line in enumerate(lines):
            if line.startswith("from "):
                prefix,names=line.split(" import ")
                lines[i]=prefix+" import "+", ".join(name for name in names.split(", ") if source.count(name)>1)
        source="\n".join(lines)+"\n"
    return source

def stage(work,key):
    module,calls=suites[key]
    sweep=work/("sweep-"+key)
    sweep.mkdir(exist_ok=True)
    vectors=Path("oracle/vectors").read_text()+Path("oracle/limits").read_text()
    expr=[e for e in vectors.splitlines() if e.split("(")[0] in calls]
    assert set(e.split("(")[0] for e in expr)==set(calls)
    for stem in providers[key]:
        shutil.copyfile(work/(stem+".lsrk"),sweep/(stem+".lsrk"))
    (sweep/"cases.lsrk").write_text(cases(key,expr))
    tests=["cases"]
    if key in ("slot","owner"):
        # Keep edge values and a sample of ordinary actions in the cheap pass.
        subset=[e for i,e in enumerate(expr) if i%11==0 or e.startswith(("gm_test_limit(","gm_test_detach("))
                or "bits: 1065353216," in e or "bits: 1065353216)" in e]
        (sweep/"fast.lsrk").write_text(cases(key,subset))
        tests.append("fast")
    pin=os.environ["K_PIN"]
    digest=sha256(pin.encode())
    for stem in tests+providers[key]:
        data=(sweep/(stem+".lsrk")).read_bytes()
        digest.update(stem.encode()+b"\0"+len(data).to_bytes(8,"little")+data)
    hashes=dict(compiler=pin,source_sha256=sha256((sweep/(module+".lsrk")).read_bytes()).hexdigest(),
                vectors_sha256=sha256(("\n".join(expr)+"\n").encode()).hexdigest(),
                tests_sha256=sha256(b"".join((sweep/(t+".lsrk")).read_bytes() for t in tests)).hexdigest(),
                inputs_sha256=digest.hexdigest())
    return sweep,hashes,len(expr)

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))

def write(path,data):
    with path.open("w") as f:
        writer=csv.DictWriter(f,list(data[0]),delimiter="\t",lineterminator="\n",quoting=csv.QUOTE_NONE)
        writer.writeheader()
        writer.writerows(data)

def verify(work):
    summary=[]
    survivors=[]
    for key,(module,_) in suites.items():
        root,hashes,n=stage(work,key)
        source=(root/(module+".lsrk")).read_text().splitlines()
        data=rows(table/(module+".tsv"))
        assert len(data)==40,module
        for r in data:
            assert r["file"]==module+".lsrk" and r["source"]==source[int(r["line"])-1].strip(),r
            assert all(r[k]==v for k,v in hashes.items()),"stale mutation inputs: "+module
            assert r["result"] in ("refused","SURVIVED"),r
            if r["result"]=="SURVIVED":
                survivors.append(tuple(r[k] for k in ("file","line","was","became")))
        summary.append(dict(suite=key,**hashes,vectors=str(n)))
    assert summary==rows(table/"inputs.tsv")
    listed=rows(Path("mutation-survivors.tsv"))
    assert all(r["reason"] for r in listed)
    assert sorted(survivors)==sorted(tuple(r[k] for k in ("file","line","was","became")) for r in listed)
    return dict(samples=40*len(summary),survivors=len(survivors),inputs=summary)

if __name__=="__main__":
    work=Path(os.environ["CARGO_TARGET_DIR"])/"metal_pacing"
    if sys.argv[1]=="verify":
        print(verify(work)["samples"])
    else:
        key=sys.argv[1]
        root,hashes,n=stage(work,key)
        module=suites[key][0]
        print(key,n,hashes["inputs_sha256"])
        if len(sys.argv)>2:
            data=rows(Path(sys.argv[2]))
            assert len(data)==40 and all(r["file"]==module+".lsrk" for r in data)
            write(table/(module+".tsv"),[dict(r,**hashes) for r in data])
            summary={r["suite"]:r for r in rows(table/"inputs.tsv")}
            summary[key]=dict(suite=key,**hashes,vectors=n)
            write(table/"inputs.tsv",[summary[k] for k in suites if k in summary])
