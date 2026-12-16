"""Count mutation samples only when the K, tests, vectors and compiler match."""
from pathlib import Path
import csv, hashlib, json, os, sys
from slots import providers
from actions import sources

common=["gm_surfaces.lsrk","../shared.lsrk","../shared/gm_callbacks.lsrk",
        "../native/native_host.lsrk","../native/native_present.lsrk"]
runner=["check.sh","oracle/fast.py","../oracle/test_report.py"]
inputs={"surface_actions":sources+runner+["oracle/actions.py","oracle/actions.rs","oracle/host_probe.rs",
            "oracle/slots.py"],
        "surfaces":common+runner+["oracle/replay.lsrk","oracle/vectors","oracle/spec.py",
            "../oracle/group.py","../vendor/base/007/digest.lsrk","../reports/duration.lsrk"],
        "view":common+["gm_view.lsrk","oracle/view.lsrk","oracle/view.py","oracle/selectors"],
        "surface_slots":providers+runner+["oracle/slots.lsrk","oracle/slots.py","oracle/slot_bounds.rs",
            "oracle/slot_controls.py","mutation-survivors.tsv"]}

def key(files):
    h=hashlib.sha256(os.environ["K_PIN"].encode())
    for file in files:
        h.update(file.encode())
        h.update(hashlib.sha256(Path(file).read_bytes()).digest())
    return h.hexdigest()

def inspect(controls):
    hashes=Path("oracle/sweeps.json")
    old=json.loads(hashes.read_text())
    report={}
    for k,paths in inputs.items():
        tsv=f"oracle/{k}-mutations.tsv"
        files=paths+[tsv]
        digest=key(files)
        if sys.argv[1:]==["record",k]:
            old[k]=digest
        if old.get(k)!=digest:
            if sys.argv[1:2]==["record"]: continue
            raise RuntimeError(f"{k}: sweep input or compiler changed, regenerate the sample")
        rows=list(csv.DictReader(Path(tsv).read_text().splitlines(),delimiter="\t"))
        assert len(rows)==40
        assert all(r["file"]==f"surfaces/gm_{k}.lsrk" and r["result"] in {"refused","SURVIVED"} for r in rows)
        refused=sum(r["result"]=="refused" for r in rows)
        report[k]=dict(sha256=digest,refused=refused,seed=1,compiler=os.environ["K_PIN"])
        if k=="surface_slots":
            report[k]["initial_survivors"]=len(rows)-refused
            report[k]["refused_on_replay"]=len(controls["refused"])
            report[k]["equivalent"]=len(controls["equivalent"])
            assert refused+len(controls["refused"])+len(controls["equivalent"])==len(rows)
        else:
            assert refused==len(rows)
    if sys.argv[1:2]==["record"]:
        assert len(sys.argv)==3 and sys.argv[2] in inputs
        hashes.write_text(json.dumps(old,indent=2)+"\n")
    return report

if __name__=="__main__":
    path=Path("evidence.json")
    data=json.loads(path.read_text())
    data["rung2"]["kmutate"]=inspect(data["rung2"]["slot_controls"])
    path.write_text(json.dumps(data,indent=2)+"\n")
