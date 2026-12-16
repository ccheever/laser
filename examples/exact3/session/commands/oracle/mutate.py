"""Run only the tests referring to the mutated module, through Wasm."""
from pathlib import Path
import tempfile, subprocess, re, os, sys, shutil, hashlib, csv, json
from render import replay

def trial(name):
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as td:
        dest=Path(td)
        src="\n".join(Path(x).read_text() for x in Path("sources.order").read_text().split())
        for f in Path("vendor/base").glob("*.lsrk"): shutil.copyfile(f,dest/f.name)
        shutil.copyfile(os.environ["SES_CLI_TYPES"],dest/"types.lsrk")
        src=src.replace('"../types.lsrk"','"types.lsrk"')
        src=src.replace('"vendor/base/','"')
        tests=re.findall(r"^pub fn test_.*?(?=^pub fn test_|\Z)",replay(),flags=re.M|re.S)
        exports=re.findall(r"^pub fn (\w+)\(",Path(name).read_text(),flags=re.M)
        keep=[x for x in tests if any(f+"(" in x for f in exports)]
        assert keep
        (dest/"trial.lsrk").write_text(src+"\n"+"\n".join(keep))
        p=subprocess.run([os.environ["LASER"],"build","trial.lsrk","--release","--lean","--target=wasm32","-o","trial.wasm"],cwd=dest)
        if p.returncode: return 1
        passed=subprocess.check_output(["node","oracle/wasm.js",dest/"trial.wasm"],text=True)
        return int(int(passed)!=len(keep))

def sweep():
    os.environ["SES_CLI_TYPES"]=str(Path("../types.lsrk").resolve())
    paths=Path("sources.order").read_text().split()
    inputs=sorted([Path(x) for x in paths]+list(Path("vendor/base").glob("*.lsrk"))+
        [Path(x) for x in ("sources.order","../types.lsrk","oracle/render.py","oracle/expanded.py","oracle/vectors.jsonl",
                           "oracle/wasm.js","oracle/refusals.lsrk","oracle/mutate.py")])
    data={str(x):hashlib.sha256(x.read_bytes()).hexdigest() for x in inputs}
    data["compiler"]=os.environ["K_PIN"]
    cache=Path("oracle/mutations.json")
    out={"inputs":data,"files":{}}
    for path in paths:
        tsv=Path("oracle",Path(path).stem+".tsv")
        args=["kmutate",path,"--root",".","--jobs","2","--seed","37","--max","20","--run","python3 oracle/mutate.py "+path,"--out",str(tsv)]
        if cache.exists():
            prior=json.loads(cache.read_text())
            rec=prior["files"].get(path)
            if rec and rec["command"]==args and prior["inputs"]==data and tsv.exists() and rec["sha256"]==hashlib.sha256(tsv.read_bytes()).hexdigest():
                out["files"][path]=rec
                continue
        p=subprocess.run(args)
        if p.returncode not in (0,1): raise RuntimeError(args)
        rows=list(csv.DictReader(tsv.open(),delimiter="\t"))
        assert rows and all(r["result"] in ("refused","SURVIVED","survived") for r in rows),rows[:1]
        out["files"][path]=dict(command=args,sha256=hashlib.sha256(tsv.read_bytes()).hexdigest(),sampled=len(rows),refused=sum(r["result"]=="refused" for r in rows))
        cache.write_text(json.dumps(out,indent=2)+"\n")
    return out["files"]

if __name__=="__main__":
    if len(sys.argv)>1: sys.exit(trial(sys.argv[1]))
    print(sweep())
