"""Isolate only the new deterministic font ABI in the mutation sample."""
from pathlib import Path
import csv, hashlib, json, os, platform, subprocess, sys, tempfile
from collections import Counter
from linked import reachable

root=Path(__file__).resolve().parent
api=Path(os.environ.get("LA_API",root.parents[1]))
name="font_abi.lsrk"
def digest(b): return hashlib.sha256(b).hexdigest()

def prepare(out):
    s=(root/"adapter/exports.lsrk").read_text()
    abi=s[s.index("fn la_job_font_product("):]
    (out/name).write_text(abi)
    cases=(root/"font_tests.lsrk").read_text()
    producer="\n".join((api/p).read_text() for p in ("shared.lsrk","text/shaper.lsrk"))
    combined=reachable(producer+"\n"+abi+"\n"+cases)
    assert "fn la_deterministic_shaper_shaper_metrics(" in combined
    (out/"producer.lsrk").write_text(combined.split("fn la_job_font_product(")[0])
    (out/"tests.lsrk").write_text(cases)
    return {p.name:digest(p.read_bytes()) for p in [out/name,out/"producer.lsrk",out/"tests.lsrk",root/"linked.py",root/"font_check.py",root/"wasm.mjs"]}

def test(out,wasm):
    source="\n".join((out/file).read_text() for file in ("producer.lsrk",name,"tests.lsrk"))
    (out/"font_cases.lsrk").write_text(source)
    env=dict(os.environ,TMPDIR=str(out))
    if platform.system()=="Darwin": env["CCC_OVERRIDE_OPTIONS"]="x-fuse-ld=lld"
    def laser(cmd,*flags):
        p=subprocess.run([os.environ["LASER"],cmd,"font_cases.lsrk",*flags,"--json"],cwd=out,
                         text=True,env=env,stdout=subprocess.PIPE)
        if p.returncode: print(p.stdout[-900:])
        p.check_returncode()
        return json.loads(p.stdout)
    d=laser("test","--target=native64")
    assert d["ok"] and d["passed"]==2 and not d["failed"] and not d["entry_errors"] and not d["fuel_exhausted"]
    assert d["test_report_version"]==2 and [e["status"] for e in d["entries"]]==["complete"]
    assert set(d["arms"])=={"pilot","native-o3","native-asan-ubsan"}
    if wasm:
        assert laser("build","--target=wasm32","--release","--lean","-o","font.wasm")["ok"]
        assert int(subprocess.check_output(["node",root/"wasm.mjs","font.wasm","2"],cwd=out))==2

def check(mode):
    with tempfile.TemporaryDirectory() as tmp:
        out=Path(tmp)
        inputs=prepare(out)
        if mode=="sample": return test(out,True)
        folder=root/"sweeps" if mode=="check" else Path(os.environ["CARGO_TARGET_DIR"])/"layout-jobs"
        path=folder/(name+".tsv")
        if mode=="sweep":
            cmd=f"python3 -B {Path(__file__).resolve()} "
            path.unlink(missing_ok=True)
            run=subprocess.run(["kmutate",name,"--root",".","--max","40","--jobs","2",
                                "--fast",cmd+"fast","--run",cmd+"test","--out",path],cwd=out)
            assert run.returncode in (0,1)
        if mode=="check": test(out,True)
        from audit import read, identity
        rows=read(path)
        assert len(rows)==40 and all(r["file"]==name and r["result"] in ("refused","SURVIVED") for r in rows)
        lines=(out/name).read_text().splitlines()
        for r in rows: assert lines[int(r["line"])-1].strip().startswith(r["source"].strip())
        alive=Counter(identity(r) for r in rows if r["result"]=="SURVIVED")
        expected=Counter(identity(r) for r in read(root/"font_survivors.tsv"))
        assert alive==expected,(alive,expected)
        pin=(api/"oracle/compiler-pin").read_text().strip()
        assert pin==(os.environ.get("K_PIN") or os.environ.get("LASER_PIN") or pin)
        record=dict(compiler=pin,inputs=inputs,tsv_sha256=digest(path.read_bytes()),seeded=40,
                    refused=40-sum(alive.values()),equivalent=sum(alive.values()))
        ledger=folder/"font_abi.json"
        if mode=="check": assert record==json.loads(ledger.read_text())
        else: ledger.write_text(json.dumps(record,indent=2,sort_keys=True)+"\n")
        return record

if __name__=="__main__":
    mode=sys.argv[1]
    if mode in ("fast","test"): test(Path.cwd(),mode=="test")
    else:
        assert mode in ("sample","sweep","review","check")
        check(mode)
