"""Rebuild the Wasm differential for each kmutate copy, including private guards."""
from pathlib import Path
import os,subprocess as sp,sys,hashlib,json,csv
from check import join,tests,lit,root,work,laser,native,evidence
from admission_cases import recorded,cases

def subject():
    return join()+tests(recorded("guidance"))+cases(lit)

def trial():
    body=subject()
    total=body.count("pub fn test_")
    folder=Path(os.environ["KMUTATE_ROOT"])
    (folder/"mutant.lsrk").write_text(body)
    (folder/"types.lsrk").write_bytes((work/"types.lsrk").read_bytes())
    sp.run([laser,"build","mutant.lsrk","--lean","--release","--target=wasm32","-o","mutant.wasm"],check=True,env=native)
    sp.run(["node","oracle/wasm.js","mutant.wasm",str(total)],check=True)

def identity():
    h=hashlib.sha256(subject().encode())
    h.update(evidence["compiler"].encode())
    for path in [Path("../types.lsrk"),*sorted(Path("vendor").rglob("*.lsrk")),
                 *sorted(Path("oracle").glob("*.jsonl")),Path("oracle/wasm.js"),
                 Path("oracle/admission_cases.py"),Path("oracle/check.py"),Path("oracle/mutate.py")]:
        h.update(path.read_bytes())
    return h.hexdigest()

def sweep():
    before=identity()
    os.environ["ADMISSION_PARENT"]=str(root.parent)
    records=[]
    failures=[]
    accepted={(x["file"],int(x["line"])) for x in csv.DictReader(Path("mutation-survivors.tsv").open(),delimiter="\t")}
    for path in reversed(Path("order").read_text().splitlines()):
        if "/" in path or path=="providers.lsrk": continue
        name=Path(path).stem
        log=work/(name+".mutations")
        output=work/(name+".tsv")
        output.unlink(missing_ok=True)
        cmd=["kmutate",path,"--root",".","--run","python3 -B oracle/mutate.py trial","--max","5","--out",str(output)]
        with log.open("w") as f:
            p=sp.run(cmd,stdout=f,stderr=sp.STDOUT)
        print(name,p.returncode,log.read_text()[-550:],flush=True)
        if not output.exists() or 'unchanged copy passed' not in log.read_text(): raise ValueError(log)
        rows=list(csv.DictReader(output.open(),delimiter="\t"))
        assert len(rows)==5
        for row in rows:
            if row["result"]=="SURVIVED" and (path,int(row["line"])) in accepted and row["was"]=="false" and row["became"]=="true": continue
            if row["result"]!="refused": failures.append(row)
        records.extend(rows)
    assert before==identity()
    report=dict(identity=before,compiler=evidence["compiler"],command="kmutate FILE --root . --run 'python3 -B oracle/mutate.py trial' --max 5",records=records)
    Path("mutations.json").write_text(json.dumps(report,indent=2)+"\n")
    if failures: raise ValueError(failures)

def audit(*,rerun=True):
    if rerun: sweep()
    record=json.loads(Path("mutations.json").read_text())
    accepted={(x["file"],int(x["line"])) for x in csv.DictReader(Path("mutation-survivors.tsv").open(),delimiter="\t")}
    rows=record["records"]
    assert record["identity"]==identity()
    assert len(rows)==45
    for row in rows:
        assert row["result"]=="refused" or (row["result"]=="SURVIVED" and (row["file"],int(row["line"])) in accepted and row["was"]=="false" and row["became"]=="true")
    assert {row["file"] for row in rows}=={p for p in Path("order").read_text().splitlines() if "/" not in p and p!="providers.lsrk"}
    evidence["checks"].append(dict(step="mutations",rung=2,command=record["command"],total=len(rows),refused=sum(x["result"]=="refused" for x in rows),identity=record["identity"]))

if __name__=="__main__":
    if "trial" in sys.argv: trial()
    else: sweep()
