"""Verify the original sweep against its exact inputs. Only sweep the new module."""
import csv, hashlib, os, shutil, subprocess
from pathlib import Path
import mutate
from check import work
from named_replay import vectors

archive=Path("oracle/sweeps")

def digest(out,extra):
    h=hashlib.sha256(os.environ["K_PIN"].encode())
    for p in sorted(out.iterdir())+list(map(Path,extra)):
        if p.is_file(): h.update(p.name.encode()+p.read_bytes())
    return h.hexdigest()

def sweep():
    out,paths,_=mutate.setup()
    original=archive/"original.order"
    assert paths==original.read_text().splitlines()+["named.lsrk"]
    shutil.copy(original,out/"order")
    (out/"named.lsrk").unlink()
    key=digest(out,["oracle/mutate.py","oracle/replay.py"])
    counts={}
    for name in paths[:-1]:
        assert (archive/name.replace(".lsrk",".sha256")).read_text().strip()==key, (name,key)
        with (archive/name.replace(".lsrk",".tsv")).open() as f:
            faults=list(csv.DictReader(f,delimiter="\t"))
        assert len(faults)==8 and all(f["file"]==name and f["result"] in ("refused","SURVIVED") for f in faults)
        counts[name]=dict(faults=len(faults),survived=sum(f["result"]=="SURVIVED" for f in faults))
    # Stage only the prerequisites of the named control cases.
    trial=work/"named-sweep"
    if trial.exists(): shutil.rmtree(trial)
    trial.mkdir()
    for name in ("key","lookup","controls","named"):
        shutil.copy(name+".lsrk",trial)
    for name in ("types","inventory","unit_controls","unit_catalog","tree_digest","text","digest"):
        shutil.copy(work/(name+".lsrk"),trial)
    for name in ("join.py","mutant.py","mutant.js"):
        shutil.copy(out/name,trial)
    shutil.copy("oracle/full.py",trial)
    dest_dir=archive/"named"
    dest_dir.mkdir(exist_ok=True)
    (trial/"order").write_text("key.lsrk\nlookup.lsrk\ncontrols.lsrk\nnamed.lsrk\n")
    (trial/"tests.in").write_text("".join(vectors()))
    new=digest(trial,["oracle/named_sweep.py","oracle/named_replay.py","oracle/named.json"])
    dest=archive/"named/named.tsv"
    stamp=archive/"named/named.sha256"
    fast="python3 -B mutant.py"
    full="python3 -B full.py"
    cmd=["kmutate","named.lsrk","--root",".","--fast",fast,"--run",full,"--jobs","2","--max","8","--out"]
    if not stamp.exists() or stamp.read_text().strip()!=new or not dest.exists():
        p=subprocess.run(cmd+[str(dest.resolve())],cwd=trial)
        assert p.returncode in [0,1] and dest.is_file()
        stamp.write_text(new+"\n")
    with dest.open() as f:
        faults=list(csv.DictReader(f,delimiter="\t"))
    assert len(faults)==8 and all(f["file"]=="named.lsrk" and f["result"] in ("refused","SURVIVED") for f in faults)
    counts["named.lsrk"]=dict(faults=len(faults),survived=sum(f["result"]=="SURVIVED" for f in faults))
    return dict(sha256=key,counts=counts,command="kmutate $FILE --root . --run 'python3 -B mutant.py' --jobs 2 --max 8 --out $TSV",
                named_sha256=new,named_command=cmd+["$TSV"],compiler=os.environ["K_PIN"])

if __name__=="__main__": print(sweep())
