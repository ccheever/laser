"""Build independent disposable cases. Save results keyed by the entire staged program."""
import hashlib, pathlib, re, json, os, shutil, sys, csv, subprocess
from check import stage, work, root, run, laser, replay
from pathlib import Path

def setup():
    out=work/"current"
    if out.exists(): shutil.rmtree(out)
    out.mkdir(exist_ok=True)
    source=stage()
    replay(source,write_only=True)
    s=(work/"replay.lsrk").read_text()
    tests=s[len(source):]
    for file in ["units","text","digest","types","inventory","unit_controls","tree_digest"]:
        shutil.copy(work/(file+".lsrk"),out)
    paths=Path("order").read_text().splitlines()
    for file in paths+["order"]:
        shutil.copy(file,out)
    (out/"tests.in").write_text(tests)
    shutil.copy("oracle/join.py",out)
    shutil.copy("oracle/mutant.py",out)
    shutil.copy("oracle/mutant.js",out)
    h=hashlib.sha256(os.environ["K_PIN"].encode())
    for path in sorted(out.iterdir())+list(map(Path,["oracle/mutate.py","oracle/replay.py"])):
        if path.is_file(): h.update(path.name.encode()+path.read_bytes())
    return out,paths,h.hexdigest()

def sweep():
    out,paths,key=setup()
    counts={}
    archive=Path("oracle/sweeps")
    archive.mkdir(exist_ok=True)
    for path in paths:
        name=path.split('.')[0]
        dest=archive/(name+".tsv")
        stamp=archive/(name+".sha256")
        if not stamp.exists() or stamp.read_text().strip()!=key or not dest.is_file():
            cmd=["kmutate",path,"--root",".","--run","python3 -B mutant.py","--jobs","2","--max","8","--out",str(dest.resolve())]
            print(" ".join(cmd),flush=True)
            p=subprocess.run(cmd,cwd=out)
            assert p.returncode in [0,1] and dest.exists()
            stamp.write_text(key+"\n")
        rows=list(csv.DictReader(dest.open(),delimiter="\t"))
        assert len(rows)==8 and all(r["result"] in ["refused","SURVIVED"] for r in rows)
        counts[path]=dict(faults=len(rows),survived=sum(r["result"]=="SURVIVED" for r in rows))
    return dict(sha256=key,counts=counts,command="kmutate $FILE --root . --run 'python3 -B mutant.py' --jobs 2 --max 8 --out $TSV")
if __name__=="__main__": print(sweep())
