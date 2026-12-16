"""Negative controls run on immutable copies of the complete replay."""
import csv, hashlib, json, os, runpy, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/"oracle"))
import check as c, test_report

calc = runpy.run_path(str(here/"run.py"))
body, fixture = calc["core"](), calc["tests"]()
work = c.work/"calc-faults"
work.mkdir(parents=True, exist_ok=True)
jobs = int(os.environ.get("KS_FAULT_JOBS", "1"))
assert jobs in (1, 2)
stage = c.stage
compiler=hashlib.sha256(Path(c.laser).read_bytes()).digest()
stage["resumed"]=[]
stage["source"] = hashlib.sha256((body+fixture).encode()).hexdigest()
original = work/"control.lsrk"
original.write_text(body+fixture)
control = json.loads(c.run(c.laser, "test", original, "--json"))
assert control["ok"] and control["arms"] == c.arms and control["passed"]>0
stage["tests"] = control["passed"]
with (here/"mutations.tsv").open() as inp:
    rows = list(csv.reader(inp, delimiter="\t"))
assert rows and len(set(row[0] for row in rows)) == len(rows)

extra=(here/"boundaries/replay.lsrk").read_text()
extended={"invalidIndex"}
stage["extended"]=sorted(extended)
full=work/"extended_control.lsrk"
full.write_text(body+fixture+extra)
result=json.loads(c.run(c.laser,"test",full,"--json"))
assert result["ok"] and result["arms"]==c.arms and result["passed"]>control["passed"]
stage["extended_tests"]=result["passed"]

def check(row):
    name, src, dest = row
    assert body.count(src)==1 and src!=dest, name
    path = work/(name+".lsrk")
    path.write_text(body.replace(src, dest)+fixture+(extra if name in extended else ""))
    # Optional incremental runs may resume exact completed negatives.
    # Require the same compiler, sources, replay, path and complete report.
    fingerprint = hashlib.sha256(path.read_bytes()+compiler).hexdigest()
    receipt = work/(name+".json")
    try:
        if os.getenv("KS_RESUME_FAULTS")=="1" and receipt.exists():
            old=json.loads(receipt.read_text())
            if old["sha256"]==fingerprint:
                data=old["report"]
                test_report.complete(data,[path],True)
                assert data["arms"]==c.arms
                stage["resumed"].append(name)
                stage["commands"].append(old["command"])
                return name,data["failed"]
        data = json.loads(c.run(c.laser, "test", path, "--json", rejected=True))
        assert not data["ok"] and data["failed"]>0 and data["arms"]==c.arms
        command=next(cmd for cmd in stage["commands"] if "/"+path.name+" --json" in cmd)
        receipt.write_text(json.dumps(dict(sha256=fingerprint,report=data,command=command)))
        return name, data["failed"]
    except Exception as error:
        (work/(name+".log")).write_text(str(error))
        print("not refused",name,str(error)[:200],flush=True)
        return name, 0
    finally:
        path.unlink()

stage["mismatches"] = {}
with ThreadPoolExecutor(max_workers=jobs) as pool:
    for name, count in pool.map(check, reversed(rows)):
        stage["mismatches"][name]=count
        if len(stage["mismatches"])%10==0:
            print("mutations",len(stage["mismatches"]),"/",len(rows),flush=True)
stage["refused"] = sorted(n for n,v in stage["mismatches"].items() if v)
(work/"results.json").write_text(json.dumps(stage,indent=2))
