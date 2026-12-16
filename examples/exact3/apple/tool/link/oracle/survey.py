"""Each mutant gets a scratch copy of only its transitive K inputs and tests."""
from pathlib import Path
import hashlib, json, os, re, shutil, subprocess, sys

def digest(folder):
    h=hashlib.sha256()
    for p in sorted(folder.iterdir()):
        h.update(p.name.encode()+b"\0"+p.read_bytes()+b"\0")
    return h.hexdigest()

def sweep(work, pin, units):
    script=Path(__file__)
    cache=Path("mutations.json")
    old=json.loads(cache.read_text()) if cache.exists() else {}
    results={}
    for name,(prefix,suffix) in units.items():
        folder=work/"survey"/name
        if folder.exists(): shutil.rmtree(folder)
        folder.mkdir(parents=True)
        shutil.copyfile(name,folder/name)
        shutil.copyfile(script,folder/"survey.py")
        (folder/"prefix").write_text(prefix)
        (folder/"suffix").write_text(suffix)
        key=digest(folder)
        if old.get(name,{}).get("sha256")==key and old[name]["pin"]==pin:
            results[name]=old[name]
            continue
        # A broken slice would make every mutant look refused.
        subprocess.run([sys.executable,"-B","survey.py",name],cwd=folder,check=True)
        (folder/"trial.lsrk").unlink()
        report=work/(name+".tsv")
        report.unlink(missing_ok=True)
        cmd=["kmutate",name,"--root",".","--jobs","1","--max","4","--seed","1","--out",str(work/(name+".tsv")),"--run","python3 -B survey.py "+name]
        p=subprocess.run(cmd,cwd=folder,text=True,capture_output=True)
        print(name,p.stdout[-800:],p.stderr[-400:],flush=True)
        if p.returncode not in (0,1): raise RuntimeError(p.stderr)
        rows=report.read_text().splitlines()
        assert len(rows)>1 and all(x.startswith(name+"\t") for x in rows[1:]), rows
        results[name]=dict(sha256=key,pin=pin,rows=rows)
        cache.write_text(json.dumps({**old,**results},indent=2)+"\n")
    cache.write_text(json.dumps(results,indent=2)+"\n")
    return results

if __name__=="__main__":
    path="trial.lsrk"
    Path(path).write_text(Path("prefix").read_text()+Path(sys.argv[1]).read_text()+Path("suffix").read_text())
    if os.getenv("AT_SDKROOT"): os.environ["SDKROOT"]=os.environ["AT_SDKROOT"]
    p=subprocess.run([os.environ["LASER"],"test",path,"--json","--pilot-fuel","50000000"],capture_output=True,text=True)
    if p.returncode: sys.exit(p.returncode)
    data=json.loads(p.stdout)
    assert data["ok"] and data["passed"] and data["entries"][0]["status"]=="complete"
