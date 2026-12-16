"""Run kmutate for the requested files, retaining previous results with their pins."""
from pathlib import Path
import hashlib, os, subprocess, sys, tempfile
from focused import suites, program

files = sorted(set(suites) | {"transport","messages","scope","hub","request","parser_messages"})
results = Path("oracle/kmutate.tsv")
pins = Path("oracle/kmutate-pins.tsv")

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def vendor_digest():
    h=hashlib.sha256()
    for path in sorted(Path("vendor").rglob("*")):
        if path.is_file():
            h.update(str(path).encode()+b"\0"+bytes.fromhex(digest(path)))
    return h.hexdigest()

def provenance_row(name,pin,vendor):
    path=name+".lsrk"
    # Include the complete selected program, with helper bodies and vectors.
    selected=hashlib.sha256(program(name).encode()).hexdigest()
    fields=[path,pin,digest(path),selected,vendor]
    fingerprint=hashlib.sha256("\0".join(fields).encode()).hexdigest()
    return "\t".join([*fields,fingerprint])

def summarize(folder):
    assert set(files)=={p.stem for p in Path(".").glob("*.lsrk") if p.stem!="types"}
    vendor = vendor_digest()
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
            provenance[path] = provenance_row(name,os.environ["K_PIN"],vendor)
        fields = rows[path].split("\t",7)
        assert fields[0]==path and fields[5]=="refused",rows[path]
        assert fields[-1].strip()==Path(path).read_text().splitlines()[int(fields[1])-1].strip(),rows[path]
        record=provenance[path].split("\t")
        assert record[2]==digest(path),path
        assert hashlib.sha256("\0".join(record[:-1]).encode()).hexdigest()==record[-1]
        if record[1]==os.environ["K_PIN"]:
            assert provenance[path]==provenance_row(name,record[1],vendor),path
    results.write_text("\n".join([header]+[rows[n+".lsrk"] for n in files])+"\n")
    pins.write_text("file\tcompiler\tsha256\tprogram_sha256\tvendor_sha256\tinputs_sha256\n"+"".join(provenance[n+".lsrk"]+"\n" for n in files))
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
