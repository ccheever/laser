"""Use the portable replay first. Retain old test slices verbatim."""
from pathlib import Path
import os, json, re, shutil, subprocess, sys
import survey

COMMAND = ("kmutate FILE --root . --jobs 2 --max 12 --seed 1 --out $WORK/FILE.tsv "
           "--fast 'python3 -B faults.py FILE' --run 'python3 -B survey.py FILE'")

def sweep(work,pin,units):
    cache=Path("mutations.json")
    old=json.loads(cache.read_text()) if cache.exists() else {}
    results={}
    for name,(prefix,suffix) in units.items():
        folder=work/"survey"/name
        if folder.exists(): shutil.rmtree(folder)
        folder.mkdir(parents=True)
        if name in ("arguments.lsrk","tables.lsrk"):
            prefix=Path("rows.lsrk").read_text()+prefix
            (folder/name).write_text(re.sub(r"^from .*","",Path(name).read_text(),flags=re.M))
            (folder/"original").write_bytes(Path(name).read_bytes())
        else:
            shutil.copyfile(name,folder/name)
        shutil.copyfile("oracle/survey.py",folder/"survey.py")
        (folder/"prefix").write_text(prefix)
        (folder/"suffix").write_text(suffix)
        previous=old.get(name,{})
        # Historical runs only read survey.py and these three files.
        if previous.get("pin")==pin and previous.get("sha256")==survey.digest(folder):
            results[name]=previous
            continue
        for script in ("faults.py","wasm.js"):
            shutil.copyfile("oracle/"+script,folder/script)
        key=survey.digest(folder)
        if previous.get("pin")==pin and previous.get("sha256")==key:
            results[name]=previous
            continue
        report=work/(name+".tsv")
        report.unlink(missing_ok=True)
        cmd=["kmutate",name,"--root",".","--jobs","2","--max","12","--seed","1","--out",str(report),
             "--fast","python3 -B faults.py "+name,"--run","python3 -B survey.py "+name]
        p=subprocess.run(cmd,cwd=folder,text=True,capture_output=True)
        print(name,p.stdout[-1700:],p.stderr[-900:],flush=True)
        if p.returncode not in (0,1) or not report.exists(): raise RuntimeError(p.stderr)
        rows=report.read_text().splitlines()
        assert len(rows)>1 and all(x.startswith(name+"\t") for x in rows[1:]), rows
        results[name]=dict(sha256=key,pin=pin,command=COMMAND,rows=rows)
        cache.write_text(json.dumps({**old,**results},indent=2)+"\n")
    cache.write_text(json.dumps(results,indent=2)+"\n")
    return results

if __name__=="__main__":
    s=Path("prefix").read_text()+Path(sys.argv[1]).read_text()+Path("suffix").read_text()
    tests=re.findall(r"^pub fn (test_link_\w+)",s,re.M)
    assert tests
    Path("fast.lsrk").write_text(s.replace("pub fn test_link_","@export_abi\npub fn test_link_"))
    subprocess.run([os.environ["LASER"],"build","fast.lsrk","--release","--lean",
                    "--target=wasm32","-o","cases.wasm"],check=True,capture_output=True)
    subprocess.run(["node","wasm.js",str(len(tests))],check=True)
