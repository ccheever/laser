"""Mutation runs use already harvested vectors and isolated compiler products."""
import csv, hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path
from replay import replay

def suite(full=False):
    data=list(map(json.loads,Path("oracle/vectors.jsonl").read_text().splitlines()))
    probes=list(map(json.loads,Path("oracle/probes.jsonl").read_text().splitlines()))
    if not full: probes=[r for r in probes if r[0]!="change"]
    return replay(data+probes).replace("pub fn test_","@export_abi\npub fn test_")

def trial():
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        code=Path("providers.lsrk").read_text()+"\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
        tests=Path("full.lsrk" if sys.argv[1]=="full" else "fast.lsrk").read_text()
        (Path(tmp)/"survey.lsrk").write_text(code+"\n"+tests)
        subprocess.run([os.environ["LASER"],"build","survey.lsrk","--dev","--lean","--target=wasm32","-o","tests.wasm"],check=True,cwd=tmp)
        subprocess.run(["node",str(Path("oracle/wasm.js").resolve()),str(tests.count("pub fn test_"))],cwd=tmp,check=True)

def sweep(work,source):
    from providers import providers
    files=Path("order").read_text().splitlines()
    identity=hashlib.sha256(source.encode())
    for name in ["order","oracle/vectors.jsonl","oracle/probes.jsonl","oracle/replay.py","oracle/boundaries.lsrk",
                 "oracle/wasm.js","oracle/sweep.py","oracle/providers.py"]:
        identity.update(Path(name).read_bytes())
    stamp=dict(compiler=os.environ["K_PIN"],sha256=identity.hexdigest())
    record=Path("oracle/sweep.json")
    results=json.loads(record.read_text()) if record.exists() else {}
    if results.get("identity")!=stamp: results=dict(identity=stamp,files={})
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        clone=Path(tmp)/"typography"
        (clone/"oracle").mkdir(parents=True)
        for name in [*files,"order","oracle/wasm.js","oracle/replay.py","oracle/sweep.py"]:
            shutil.copyfile(name,clone/name)
        (clone/"providers.lsrk").write_text(providers())
        (clone/"fast.lsrk").write_text(suite())
        (clone/"full.lsrk").write_text(suite(True))
        for name in files:
            if name in results["files"]: continue
            log=work/(name+".tsv")
            prefix='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/sweep.py '
            cmd=["kmutate",name,"--root",".","--fast",prefix+"fast","--run",prefix+"full","--jobs","1","--max","40","--seed","1","--out",str(log)]
            p=subprocess.run(cmd,cwd=clone)
            if p.returncode>1: raise RuntimeError(name)
            rows=list(csv.DictReader(log.read_text().splitlines(),delimiter="\t",quoting=csv.QUOTE_NONE))
            results["files"][name]=rows
            record.write_text(json.dumps(results,indent=2)+"\n")
    return results

if __name__=="__main__":
    if len(sys.argv)>1: trial()
    else:
        from check import work,sources
        sweep(work,sources())
