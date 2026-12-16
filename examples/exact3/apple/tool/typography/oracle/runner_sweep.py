"""Keep the schedule/runner subgraph independent of the Swift and geometry runs."""
import csv, json, os, hashlib, tempfile, subprocess, sys
from pathlib import Path
import runner

def run(work):
    from providers import selected
    impl=Path("runner.lsrk").read_text()
    helpers=selected(Path("reference.lsrk").read_text(),"at_typography_count")
    helpers+=selected(Path("support.lsrk").read_text(),"at_typography_presented")
    vectors=Path("oracle/runner.jsonl").read_text()
    tests=runner.cases(list(map(json.loads,vectors.splitlines()))).replace("pub fn test_","@export_abi\npub fn test_")
    stamp=hashlib.sha256((impl+helpers+tests+vectors).encode())
    for name in ["oracle/runner.py","oracle/runner_sweep.py","oracle/wasm.js"]:
        stamp.update(Path(name).read_bytes())
    identity=dict(compiler=os.environ["K_PIN"],sha256=stamp.hexdigest())
    record=Path("oracle/runner-sweep.json")
    if record.exists() and (data:=json.loads(record.read_text()))["identity"]==identity: return data
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        clone=Path(tmp)
        (clone/"runner.lsrk").write_text(impl)
        (clone/"helpers.lsrk").write_text(helpers)
        (clone/"cases.lsrk").write_text(tests)
        (clone/"wasm.js").write_bytes(Path("oracle/wasm.js").read_bytes())
        cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat helpers.lsrk runner.lsrk cases.lsrk > tests.lsrk && "$LASER" build tests.lsrk --dev --lean --target=wasm32 -o tests.wasm && node wasm.js '+str(tests.count("pub fn test_"))
        log=work/"runner.tsv"
        p=subprocess.run(["kmutate","runner.lsrk","--root",".","--max","40","--jobs","1",
                          "--seed","1","--run",cmd,"--out",str(log)],cwd=clone)
        if p.returncode>1: raise RuntimeError("runner sweep failed")
        rows=list(csv.DictReader(log.read_text().splitlines(),delimiter="\t",quoting=csv.QUOTE_NONE))
        assert rows
        data=dict(identity=identity,files={"runner.lsrk":rows})
        record.write_text(json.dumps(data,indent=2)+"\n")
        return data

if __name__=="__main__": run(Path(os.environ["TMPDIR"]))
