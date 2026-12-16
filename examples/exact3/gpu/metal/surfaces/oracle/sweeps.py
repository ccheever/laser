"""Count mutation samples only when the K, tests, vectors and compiler match."""
from pathlib import Path
import csv, hashlib, json, os, sys
from slots import providers
from actions import sources

common=["gm_surfaces.lsrk","../shared.lsrk","../shared/gm_callbacks.lsrk",
        "../native/native_host.lsrk","../native/native_present.lsrk"]
inputs={"surface_actions":sources+["oracle/actions.py","oracle/actions.rs","oracle/host_probe.rs",
            "oracle/slots.py","../oracle/test_report.py","check.sh"],
        "surfaces":common+["oracle/replay.lsrk","oracle/vectors","../oracle/group.py"],
        "view":common+["gm_view.lsrk","oracle/view.lsrk","oracle/view.py","oracle/selectors"],
        "surface_slots":providers+["oracle/slots.lsrk","oracle/slots.py","../oracle/test_report.py"]}

def key(files,prior=None):
    h=hashlib.sha256(os.environ["K_PIN"].encode())
    for file in files:
        h.update(file.encode())
        if file=="../oracle/group.py" and prior:
            h.update(bytes.fromhex(prior["sha256"]))
        else:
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
        prior=None
        if old.get(k)!=digest and k=="surfaces" and "prior_driver" in old:
            prior=old["prior_driver"]
            digest=key(files,prior)
        if old.get(k)!=digest:
            report[k]={"skipped":"different inputs or compiler, run a new sweep"}
            continue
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
        if prior:
            report[k]["historical_driver"]=prior
    if sys.argv[1:2]==["record"]:
        assert len(sys.argv)==3 and sys.argv[2] in inputs
        hashes.write_text(json.dumps(old,indent=2)+"\n")
    return report

if __name__=="__main__":
    path=Path("evidence.json")
    data=json.loads(path.read_text())
    data["rung2"]["kmutate"]=inspect(data["rung2"]["slot_controls"])
    path.write_text(json.dumps(data,indent=2)+"\n")
