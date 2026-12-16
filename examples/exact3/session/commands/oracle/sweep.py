"""Reuse the unchanged five-module sweep and sample changed sources independently."""
import csv, hashlib, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path
from rows import row_tests, replay, scalar_tests

def digest(data):
    return hashlib.sha256(data).hexdigest()

def sha(path):
    return digest(Path(path).read_bytes())

def trial(name,fast):
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as td:
        dest=Path(td)
        src="\n".join(Path(x).read_text() for x in Path("sources.order").read_text().split())
        for f in Path("vendor/base").glob("*.lsrk"): shutil.copyfile(f,dest/f.name)
        shutil.copyfile(os.environ["SES_CLI_TYPES"],dest/"types.lsrk")
        src=src.replace('"../types.lsrk"','"types.lsrk"').replace('"vendor/base/','"')
        if name=="clock.lsrk": src=Path(name).read_text()
        if not fast and name!="clock.lsrk": tests=replay()
        elif name=="rows.lsrk": tests=row_tests()
        else:
            cases=re.findall(r"^pub fn test_.*?(?=^pub fn test_|\Z)",scalar_tests(),flags=re.M|re.S)
            exports=re.findall(r"^pub fn (\w+)\(",Path(name).read_text(),flags=re.M)
            tests="\n".join(t for t in cases if any(f+"(" in t for f in exports))
        count=tests.count("pub fn test_")
        assert count
        (dest/"trial.lsrk").write_text(src+"\n"+tests)
        laser=os.environ["LASER"]
        if not fast:
            if name=="clock.lsrk":
                shutil.copyfile("oracle/float_bits.rs",dest/"float_bits.rs")
                subprocess.run([laser,"build","trial.lsrk","--release","--lean","--emit-abi",".","--static-lib","libtrial.a"],cwd=dest,check=True)
                subprocess.run(["rustc","-O","--edition=2021","float_bits.rs","-Lnative=.","-lstatic=trial"],cwd=dest,check=True)
                subprocess.run(["./float_bits"],cwd=dest,check=True)
            data=json.loads(subprocess.check_output([laser,"test","trial.lsrk","--pilot-fuel","50000000","--json"],cwd=dest))
            return int(not data["ok"] or data["passed"]!=count)
        subprocess.run([laser,"build","trial.lsrk","--release","--lean","--target=wasm32","-o","trial.wasm"],cwd=dest,check=True)
        passed=subprocess.check_output(["node","oracle/wasm.js",dest/"trial.wasm"],text=True)
        return int(int(passed)!=count)

def sweep():
    os.environ["SES_CLI_TYPES"]=str(Path("../types.lsrk").resolve())
    order=Path("sources.order")
    files=order.read_text().split()
    legacy=json.loads(Path("oracle/mutations.json").read_text())
    old=legacy["inputs"]
    current={x:sha(x) for x in old if x!="compiler"}
    current["compiler"]=os.environ["K_PIN"]
    # Reconstruct the exact input list of the scalar-only command. Its
    # test generator, vectors, vendors and five K bodies are unchanged.
    prefix=order.read_bytes().removesuffix(b"rows.lsrk\n")
    # The four unchanged modules never reference the standalone clock
    # export. The batch module calls it, so its ledger depends on both.
    verified={**current,"clock.lsrk":old["clock.lsrk"],"sources.order":digest(prefix)}==old
    for x in files+list(map(str,Path("vendor/base").glob("*.lsrk")))+[
            "oracle/rows.py","oracle/rows.lsrk","oracle/sweep.py","oracle/float_bits.rs"]:
        current[x]=sha(x)
    cache=Path("oracle/batch-mutations.json")
    saved=json.loads(cache.read_text()) if cache.exists() else {}
    records={}
    for name in files:
        ledger=Path("oracle",Path(name).stem+".tsv")
        previous=legacy["files"].get(name)
        if name=="clock.lsrk": ledger=Path("oracle/clock-batch.tsv")
        if verified and previous and name!="clock.lsrk" and "ses_cli_clock_time(" not in Path(name).read_text() and sha(ledger)==previous["sha256"]:
            records[name]=previous
            continue
        args=["kmutate",name,"--root",".","--jobs","2","--seed","37","--max","40",
              "--fast","python3 oracle/sweep.py fast "+name,"--run","python3 oracle/sweep.py test "+name,"--out",str(ledger)]
        rec=saved.get(name,{})
        if rec.get("inputs")==current and rec["result"]["command"]==args and ledger.exists() and sha(ledger)==rec["result"]["sha256"]:
            records[name]=rec["result"]
            continue
        p=subprocess.run(args)
        if p.returncode not in (0,1): raise RuntimeError(args)
        rows=list(csv.DictReader(ledger.open(),delimiter="\t"))
        assert rows and all(r["result"] in ("refused","SURVIVED","survived") for r in rows)
        result=dict(command=args,sha256=sha(ledger),sampled=len(rows),refused=sum(r["result"]=="refused" for r in rows))
        records[name]=result
        saved[name]=dict(inputs=current,result=result)
        cache.write_text(json.dumps(saved,indent=2)+"\n")
    return records

if __name__=="__main__":
    if len(sys.argv)>1: sys.exit(trial(sys.argv[2],sys.argv[1]=="fast"))
    for name,r in sweep().items(): print(name,r["refused"],r["sampled"])
