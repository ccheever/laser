"""Use the fixed Rust corpus of one file before trying the larger replay."""
from pathlib import Path
from collections import Counter
import csv, hashlib, json, os, re, subprocess, tempfile
import providers, replay, runner, sizes

def tests(rows):
    return replay.replay(rows).split(Path("oracle/boundaries.lsrk").read_text())[0]

def pieces(name,provider):
    # The full stage includes the fast stage. Both run in the mutant copy.
    if name in ("runner","sizes"):
        helpers=""
        if name=="runner":
            helpers=providers.selected(Path("reference.lsrk").read_text(),"at_typography_count")
            helpers+=providers.selected(Path("support.lsrk").read_text(),"at_typography_presented")
        raw=Path("oracle/"+name+".jsonl").read_text()
        code=(runner if name=="runner" else sizes).cases(list(map(json.loads,raw.splitlines())))
        return helpers,code.split("pub fn test_at_typography_"+("late_reply" if name=="runner" else "bad_size_0"))[0],code,raw
    kinds={"geometry":["geometry"],"readback":["ink","spacing","paragraph"],
           "support":["schedule","frontend"],"reference":["reference"],"probes":["marker","build","change"]}[name]
    raw=Path("oracle/"+("probes" if name=="probes" else "vectors")+".jsonl").read_text()
    rows=[r for r in map(json.loads,raw.splitlines()) if r[0] in kinds]
    fast=tests([r for r in rows if r[0]!="change"])
    extra={"geometry":["short"],"readback":["short"],"reference":["refusal"],
           "support":["seed"],"probes":["edit","probe_limits"]}[name]
    guards=Path("oracle/boundaries.lsrk").read_text()
    more="".join(m[0] for m in re.finditer(r"^pub fn test_at_typography_(\w+)\(.*?(?=^pub fn |\Z)",guards,re.M|re.S) if m[1] in extra)
    helpers=""
    if name in ("support","probes"): helpers=provider
    if name=="support": helpers+=Path("reference.lsrk").read_text()
    if name=="probes": helpers+=providers.selected(Path("support.lsrk").read_text(),"at_typography_matches")
    if name=="readback": helpers=Path("geometry.lsrk").read_text()
    if name=="geometry": helpers=Path("readback.lsrk").read_text()
    limits=Path("oracle/"+name+"_limits.lsrk")
    if limits.exists(): more+=limits.read_text()
    return helpers,fast+more,tests(rows)+more,json.dumps(rows,ensure_ascii=False)

def fingerprint(name,parts):
    files=[name+".lsrk","oracle/wasm.js","oracle/sweeps.py","oracle/providers.py","oracle/replay.py"]
    if name in ("runner","sizes"): files.append("oracle/"+name+".py")
    stamp=hashlib.sha256(os.environ["K_PIN"].encode())
    for data in [*(p.encode() for p in parts),*(Path(p).read_bytes() for p in files)]:
        stamp.update(len(data).to_bytes(8,"big"))
        stamp.update(data)
    return stamp.hexdigest()

def sample(work,name,parts):
    filename=name+".lsrk"
    with tempfile.TemporaryDirectory(dir=work) as directory:
        small=Path(directory)
        (small/filename).write_bytes(Path(filename).read_bytes())
        (small/"wasm.js").write_bytes(Path("oracle/wasm.js").read_bytes())
        (small/"provider.lsrk").write_text(parts[0]+"\n")
        def command(stage,code):
            assert code.count("pub fn test_")>0
            (small/(stage+".lsrk")).write_text("\n"+code.replace("pub fn test_","@export_abi\npub fn test_"))
            return ('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
                    +'cat provider.lsrk '+filename+' '+stage+'.lsrk > trial.lsrk && '
                    +'"$LASER" build trial.lsrk --dev --lean --target=wasm32 -o tests.wasm && '
                    +'node wasm.js '+str(code.count("pub fn test_")))
        log=work/(filename+".tsv")
        cmd=["kmutate",filename,"--root",".","--fast",command("fast",parts[1]),
             "--run",command("all",parts[2]),"--max","40","--jobs","1","--seed","1","--out",str(log)]
        if subprocess.run(cmd,cwd=small).returncode not in (0,1): raise RuntimeError(filename)
        rows=list(csv.DictReader(log.read_text().splitlines(),delimiter="\t",quoting=csv.QUOTE_NONE))
        assert rows and all(r["file"]==filename for r in rows)
        return rows

def survey(work):
    out=Path(os.environ["TYPO_OUT"])/"mutations.json"
    record=Path("oracle/mutations.json")
    previous=json.loads(record.read_text()) if record.exists() else {}
    local=json.loads(out.read_text()) if out.exists() else {}
    provider=providers.providers()
    results={}
    for file in Path("order").read_text().splitlines():
        name=Path(file).stem
        parts=pieces(name,provider)
        digest=fingerprint(name,parts)
        match=next((entry for entry in [previous.get(file),local.get(file)] if entry and entry["sha256"]==digest),None)
        if not match:
            rows=sample(work,name,parts)
            match=dict(compiler=os.environ["K_PIN"],sha256=digest,rows=rows)
        results[file]=match
        out.write_text(json.dumps({**local,**results},indent=2)+"\n")
    out.write_text(json.dumps(results,indent=2)+"\n")
    rows=[r for file,item in results.items() for r in item["rows"]]
    assert all(item["rows"] and all(r["file"]==file for r in item["rows"]) for file,item in results.items())
    counts=Counter(r["result"] for r in rows)
    def key(row):
        return tuple(row[k] for k in ("file","line","was","became"))
    reasons=list(csv.DictReader(Path("mutation-survivors.tsv").open(),delimiter="\t"))
    assert all(r["reason"] for r in reasons)
    assert {key(r) for r in rows if r["result"]!="refused"}=={key(r) for r in reasons}
    assert all(r["result"] in ("refused","SURVIVED") for r in rows)
    print("kmutate",dict(counts),flush=True)
    return dict(command="./check.sh sweep",files=len(results),counts=dict(counts),
        inputs={file:{k:v for k,v in entry.items() if k!="rows"} for file,entry in results.items()})

if __name__=="__main__": survey(Path(os.environ["TMPDIR"]))
