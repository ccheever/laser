"""Bind each sample to the actual compiler, mutated copies and driver inputs."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys
from mutant import OPS, examples, execute, source
import subprocess
from pins import pins


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs(pin):
    files = [Path("../types.lsrk"), Path("check.sh"), Path("oracle/vectors.tsv"),
             *Path(".").glob("*.lsrk"), *Path("oracle").rglob("*.lsrk"),
             *(Path("oracle")/name for name in ("mutant.py", "replay.py", "loans.py",
                                                 "survivors.py", "pins.py", "mutate.sh", "vendor.py")),
             *(p for p in Path("vendor").rglob("*") if p.is_file())]
    return {str(p):digest(p) for p in sorted(files)} | {
        "compiler_pin":hashlib.sha256(pin.encode()).hexdigest()
    }


def rows(path):
    with open(path) as stream:
        return list(csv.DictReader(stream, delimiter='\t'))


def stalled(faults):
    # Deleting the exit from the permutation loop or admitting equality
    # after digit exhaustion / bisection prevents these loops terminating.
    guards={("if i==j: break","false"), ("while hours>0:",">="), ("while lo<hi:","<=")}
    for f in faults:
        if (f["source"],f["became"]) in guards and f["result"]=="refused":
            original=Path(f["file"]).read_text()
            assert original.count(f["source"])==1
            changed=original.replace(f["source"],f["source"].replace(f["was"],f["became"]))
            yield hashlib.sha256(changed.encode()).hexdigest(),original,changed


def confirm_stalls(faults,seen,module):
    # Only accept a driver exception after independently reproducing the
    # exact changed bytes and observing timeout of the executable itself.
    timeouts=[]
    impl=source()
    tests=examples(Path("oracle/vectors.tsv").read_text(),None if module=="live_time" else module)
    assert execute(impl,tests)[1]==0
    for sha,original,changed in stalled(faults):
        assert sha in seen and impl.count(original)==1
        try:
            execute(impl.replace(original,changed),tests)
        except subprocess.TimeoutExpired as e:
            if e.cmd==["./verify"] and e.timeout==10:
                timeouts.append(sha)
                continue
            raise
        raise RuntimeError(f"unconfirmed stall {sha}")
    if not timeouts:
        raise RuntimeError("unexplained mutation driver failure")
    return timeouts


def verify(record, pin):
    current=inputs(pin["compiler"])
    assert set(record["results"])==set(OPS)
    refused=seeded=invalid=stalls=0
    for module, row in record["results"].items():
        if row["compiler"]!=pin["compiler"] or row["exact3"]!=pin["exact3"]:
            raise RuntimeError(f"{module} sweep pin changed")
        if row["inputs_sha256"]!=current:
            old=row["inputs_sha256"]
            changed=sorted(k for k in old.keys()|current.keys() if old.get(k)!=current.get(k))
            raise RuntimeError(f"stale {module} mutation inputs {changed}")
        assert row["file_sha256"]==current[module+".lsrk"]
        assert row["seeded"]==len(row["faults"])==len(row["mutants_sha256"])==40
        assert row["refused"]==sum(f["result"]=="refused" for f in row["faults"])
        found={(f["file"],f["line"],f["was"]+" to "+f["became"]) for f in row["faults"] if f["result"]=="SURVIVED"}
        known={(r["file"],r["line"],r["change"]) for r in rows("mutation-survivors.tsv")
               if r["sample"]==str(row["seed"]) and Path(r["file"]).stem==module}
        if known!=found or row["refused"]+len(found)!=row["seeded"]:
            raise RuntimeError(f"{module}: unexpected survivors {found-known}, stale explanations {known-found}")
        assert set(row["invalid_ranges"])<=set(row["mutants_sha256"])
        assert len(row["invalid_ranges"])==sum(f["was"]=="<" and "..<" in f["source"] and f["result"]=="refused" for f in row["faults"])
        assert set(row["stalls"])<=set(row["mutants_sha256"])
        assert row["stalls"]==[sha for sha,_,_ in stalled(row["faults"])]
        stalls+=len(row["stalls"])
        invalid+=len(row["invalid_ranges"])
        refused+=row["refused"]
        seeded+=row["seeded"]
    assert record["total"]==dict(seeded=seeded,refused=refused,invalid_ranges=invalid,stalls=stalls)
    print(f"verified {len(current)} inputs for each sample, {refused}/{seeded} refused ({invalid} syntax errors, {stalls} stalls)",flush=True)
    return {**record["total"], "manifest_sha256":digest(Path("mutations.json"))}


if __name__=="__main__":
    env=os.environ
    pin=pins(Path(env["RUST_TREE"]),env["LASER"])
    path=Path("mutations.json")
    results=json.loads(path.read_text())["results"] if path.exists() else {}
    hashes=inputs(pin["compiler"])
    for module in sys.argv[1:]:
        work=Path(env["TMPDIR"])
        faults=rows(work/(module+".tsv"))
        assert len(faults)==40 and all(f["result"] in ("refused","SURVIVED") for f in faults)
        for f in faults:
            f.pop("seconds",None)
        original=hashes[module+".lsrk"]
        seen={p.name for p in (work/(module+"-digests")).iterdir()}
        stalls=[]
        if "driver-error" in seen:
            stalls=confirm_stalls(faults,seen,module)
            seen.remove("driver-error")
        assert original in seen and len(seen)==1+len(faults), (module,len(seen))
        invalid=sorted(name for name in seen if (work/(module+"-digests")/name).read_text()=="invalid range")
        results[module]=dict(stalls=stalls,invalid_ranges=invalid,**pin,seed=41,command="oracle/mutate.sh "+module,fast="python3 -B oracle/mutant.py "+module,
                             run="python3 -B oracle/mutant.py",seeded=len(faults),refused=sum(f["result"]=="refused" for f in faults),
                             file_sha256=original,inputs_sha256=hashes,mutants_sha256=sorted(seen-{original}),faults=faults)
    total={k:sum(r[k] for r in results.values()) for k in ("seeded","refused")}
    total.update({k:sum(len(r[k]) for r in results.values()) for k in ("stalls","invalid_ranges")})
    record=dict(results=results,total=total)
    path.write_text(json.dumps(record,indent=2)+"\n")
    verify(record,pin)
