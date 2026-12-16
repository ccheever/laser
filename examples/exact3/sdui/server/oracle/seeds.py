"""Run kmutate for the requested files, retaining previous results with their pins."""
from pathlib import Path
import hashlib, os, subprocess, sys, tempfile
from focused import suites

files = sorted(set(suites) | {"transport","messages","scope","hub","request","parser_messages"})
results = Path("oracle/kmutate.tsv")
pins = Path("oracle/kmutate-pins.tsv")

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def summarize(folder):
    assert set(files)=={p.stem for p in Path(".").glob("*.lsrk") if p.stem!="types"}
    rows = {}
    provenance = {}
    if results.exists():
        header,*prior = results.read_text().splitlines()
        rows = {line.split("\t")[0]:line for line in prior}
    if pins.exists():
        provenance = {line.split("\t")[0]:line for line in pins.read_text().splitlines()[1:]}
    for name in files:
        path = name+".lsrk"
        trial = folder/(name+".tsv")
        if trial.exists():
            header,rows[path] = trial.read_text().splitlines()
            provenance[path] = "\t".join([path,os.environ["K_PIN"],digest(path)])
        fields = rows[path].split("\t",7)
        assert fields[0]==path and fields[5]=="refused",rows[path]
        assert fields[-1].strip()==Path(path).read_text().splitlines()[int(fields[1])-1].strip(),rows[path]
        assert provenance[path].split("\t")[2]==digest(path),path
    results.write_text("\n".join([header]+[rows[n+".lsrk"] for n in files])+"\n")
    pins.write_text("file\tcompiler\tsha256\n"+"".join(provenance[n+".lsrk"]+"\n" for n in files))
    print("Recorded",len(files),"survived 0")

def sample(folder,names):
    for name in names:
        assert name in files,name
        cmd='python3 -B oracle/focused.py '+name
        out=folder/(name+".tsv")
        r=subprocess.run(["kmutate",name+".lsrk","--root",".","--max","1","--seed","1","--jobs","1","--out",out,"--run",cmd])
        assert r.returncode==0,name

if __name__=="__main__":
    with tempfile.TemporaryDirectory() as d:
        folder=Path(d)
        sample(folder,[Path(f).stem for f in sys.argv[1:]] or files)
        summarize(folder)
