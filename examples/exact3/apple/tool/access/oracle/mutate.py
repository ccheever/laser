"""One production file, its private checks and fixed vectors, per sweep."""
import csv,hashlib,json,os,shutil,subprocess,sys
from pathlib import Path

def trial():
    body=Path("prelude").read_text()+"\n"+Path(sys.argv[1]).read_text()+"\n"+Path("cases").read_text()
    Path("trial.lsrk").write_text(body)
    if sys.argv[-1]=="native":
        report=json.loads(subprocess.check_output([os.environ["LASER"],"test","trial.lsrk","--json","--native-timeout-ms","3600000"],text=True))
        entry,=report["entries"]
        assert report["ok"] and report["passed"]==body.count("pub fn test_") and entry["status"]=="complete"
        return
    subprocess.run([os.environ["LASER"],"build","trial.lsrk","--release","--lean","--target=wasm32","-o","trial.wasm"],check=True)
    subprocess.run(["node","wasm.js","trial.wasm",str(body.count("pub fn test_"))],check=True)

def audit(ctx):
    import observations
    directory=ctx.work/"faults"
    directory.mkdir(exist_ok=True)
    private=Path("oracle/private.lsrk").read_text().split("pub fn test_access_")[1:]
    cache=Path("mutations.json")
    history=json.loads(cache.read_text()) if cache.exists() else {}
    prior=directory/"mutations.json"
    pending=json.loads(prior.read_text()) if prior.exists() else {}
    for path in sorted(Path(".").glob("*.lsrk")):
        stage=directory/path.stem
        if stage.exists(): shutil.rmtree(stage)
        stage.mkdir()
        command="python3 -B mutate.py "+path.name
        shutil.copyfile(path,stage/path.name)
        shutil.copyfile("oracle/mutate.py",stage/"mutate.py")
        shutil.copyfile(ctx.parent/"admission/oracle/wasm.js",stage/"wasm.js")
        (stage/"prelude").write_text(ctx.join(vendor=True))
        cases=ctx.tests() if path.stem=="socket" else observations.cases(ctx,path.stem)
        cases+="".join("pub fn test_access_"+v for v in private if v.startswith(path.stem+"_"))
        assert cases.count("pub fn test_")>=2
        (stage/"cases").write_text(cases)
        key=hashlib.sha256(ctx.compiler.encode())
        for f in sorted(stage.iterdir()): key.update(f.read_bytes())
        identity=key.hexdigest()
        if pending.get(path.name,{}).get("identity")==identity:
            history[path.name]=pending[path.name]
        if history.get(path.name,{}).get("identity")!=identity:
            output=directory/(path.stem+".tsv")
            output.unlink(missing_ok=True)
            cmd=["kmutate",path.name,"--root",".","--fast",command,"--run",command+" native","--max","40","--jobs","2","--out",str(output)]
            result=subprocess.run(cmd,cwd=stage,env=ctx.native,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            (directory/(path.stem+".log")).write_text(result.stdout)
            print(path.name,result.stdout[-480:])
            assert "unchanged copy passed" in result.stdout
            records=list(csv.DictReader(output.open(),delimiter="\t"))
            assert records and all(r["result"] in ("refused","SURVIVED","survived") for r in records), records
            history[path.name]=dict(identity=identity,compiler=ctx.compiler,command=ctx.clean(__import__("shlex").join(cmd)),records=records)
            prior.write_text(json.dumps(history,indent=2,sort_keys=True)+"\n")
        record=history[path.name]
        refused=sum(r["result"]=="refused" for r in record["records"])
        ctx.report["checks"].append(dict(step="mutate "+path.name,rung=2,command=record["command"],identity=identity,
                                         total=len(record["records"]),refused=refused))
    (ctx.work/cache).write_text(json.dumps(history,indent=2,sort_keys=True)+"\n")
    survivors=[row for f in history.values() for row in f["records"] if row["result"]!="refused"]
    if survivors:
        reasons=Path("mutation-survivors.tsv")
        if not reasons.exists(): raise ValueError(survivors)
        accepted=list(csv.DictReader(reasons.open(),delimiter="\t"))
        assert all(x.get("reason") for x in accepted)
        def keys(rows): return sorted((r["file"],r["line"],r["was"],r["became"]) for r in rows)
        assert keys(accepted)==keys(survivors),survivors

if __name__=="__main__": trial()
