"""Rebuild the Wasm differential for each kmutate copy, including private guards."""
from pathlib import Path
import shlex,os,subprocess as sp,sys,hashlib,json,csv
if os.environ.get("KMUTATE_ROOT"): os.environ["AT_WORK"]=os.environ["KMUTATE_ROOT"]
from check import join,tests,lit,root,work,laser,native,evidence
from admission_cases import recorded,cases

def subject():
    return join()+tests(recorded("guidance"))+cases(lit)

def trial(mode):
    body=subject()
    total=body.count("pub fn test_")
    folder=Path(os.environ["KMUTATE_ROOT"])
    (folder/"mutant.lsrk").write_text(body)
    if mode=="slow":
        sp.run([laser,"test","mutant.lsrk","--native-timeout-ms","3600000"],check=True,env=native)
        return
    sp.run([laser,"build","mutant.lsrk","--lean","--release","--target=wasm32","-o","mutant.wasm"],check=True,env=native)
    sp.run(["node","oracle/wasm.js","mutant.wasm",str(total)],check=True)


def hashes(paths):
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}

def production():
    paths=[Path("../types.lsrk"),*sorted(Path("vendor").rglob("*.lsrk")),
           *sorted(Path("oracle").glob("*.jsonl")),Path("oracle/wasm.js"),
           Path("oracle/admission_cases.py"),Path("oracle/check.py"),Path("oracle/mutate.py"),
           Path("oracle/project.py"),Path("oracle/toolchain.py"),Path("oracle/private.lsrk"),
           Path("order"),*map(Path,Path("order").read_text().splitlines())]
    return dict(hashes(paths),joined=hashlib.sha256(subject().encode()).hexdigest())

def validate(record,paths,inputs):
    assert record["compiler"]==evidence["compiler"] and record["inputs"]==inputs,"stale mutation record"
    rows=record["records"]
    accepted={(x["file"],int(x["line"])) for x in csv.DictReader(Path("mutation-survivors.tsv").open(),delimiter="\t") if x["reason"].strip()}
    assert {row["file"] for row in rows}==set(paths)
    for row in rows:
        assert row["result"]=="refused" or (row["result"]=="SURVIVED" and (row["file"],int(row["line"])) in accepted and row["was"]=="false" and row["became"]=="true"),row
    return dict(step="mutations",rung=2,command=record["command"],total=len(rows),
                refused=sum(x["result"]=="refused" for x in rows),files=paths,
                identity=hashlib.sha256(json.dumps(inputs,sort_keys=True).encode()).hexdigest())

def audit():
    from observe import inputs,names,obs
    paths=[p for p in Path("order").read_text().splitlines() if "/" not in p and p!="providers.lsrk"]
    records=[(Path("mutations.json"),paths,production())]
    for name in names:
        records.append((obs/(name+".mutations.json"),[str(obs/(name+".lsrk"))],hashes(inputs(name))))
    for path,files,fingerprint in records:
        row=validate(json.loads(path.read_text()),files,fingerprint)
        evidence["checks"].append(row)
        print(path,row["refused"],"/",row["total"],flush=True)

def sweep(name):
    from observe import inputs,obs,names
    if name in names:
        path=str(obs/(name+".lsrk"))
        stage="python3 -B oracle/observe.py {} "+name
        record=obs/(name+".mutations.json")
        fingerprint=lambda:hashes(inputs(name))
    else:
        assert name+".lsrk" in Path("order").read_text().splitlines() and "/" not in name and name!="providers"
        path=name+".lsrk"
        stage="python3 -B oracle/mutate.py {}"
        record=work/(name+".mutations.json")
        fingerprint=production
    before=fingerprint()
    os.environ["ADMISSION_PARENT"]=str(root.parent)
    output=work/(name+".tsv")
    output.unlink(missing_ok=True)
    cmd=["kmutate",path,"--root",".","--fast",stage.format("fast"),"--run",stage.format("slow"),
         "--max","40","--jobs","2","--out",str(output)]
    log=work/(name+".mutations")
    with log.open("w") as f:
        p=sp.run(cmd,stdout=f,stderr=sp.STDOUT)
    print(name,p.returncode,log.read_text()[-550:],flush=True)
    assert 'unchanged copy passed' in log.read_text() and output.exists(),log
    rows=list(csv.DictReader(output.open(),delimiter="\t"))
    assert rows and before==fingerprint()
    report=dict(inputs=before,compiler=evidence["compiler"],command=shlex.join(cmd[:-2]),records=rows)
    print(validate(report,[path],before))
    record.write_text(json.dumps(report,indent=2)+"\n")

if __name__=="__main__":
    name,=sys.argv[1:]
    if name in ("fast","slow"): trial(name)
    elif name=="audit": audit()
    else: sweep(name)
