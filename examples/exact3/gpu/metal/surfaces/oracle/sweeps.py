"""Report only sampled mutations made on this compiler and these inputs."""
from pathlib import Path
import csv, hashlib, json, os, sys
common=["gm_surfaces.lsrk","../shared.lsrk","../shared/gm_callbacks.lsrk",
        "../native/native_host.lsrk","../native/native_present.lsrk"]
inputs={"surfaces":common+["oracle/replay.lsrk","oracle/vectors","../oracle/group.py"],
        "view":common+["gm_view.lsrk","oracle/view.lsrk","oracle/view.py","oracle/selectors"]}

def key(files):
    h=hashlib.sha256(os.environ["K_PIN"].encode())
    for file in files:
        h.update(file.encode())
        h.update(hashlib.sha256(Path(file).read_bytes()).digest())
    return h.hexdigest()

def inspect():
    hashes=Path("oracle/sweeps.json")
    current={k:key(files+[f"oracle/{k}-mutations.tsv"]) for k,files in inputs.items()}
    if sys.argv[1:]==["record"]:
        hashes.write_text(json.dumps(current,indent=2)+"\n")
    old=json.loads(hashes.read_text())
    report={}
    for k,digest in current.items():
        if old[k]!=digest:
            report[k]={"skipped":"different inputs or compiler, run a new sweep"}
            continue
        rows=list(csv.DictReader(Path(f"oracle/{k}-mutations.tsv").read_text().splitlines(),delimiter="\t"))
        assert rows
        assert all(r["file"]==f"surfaces/gm_{k}.lsrk" and r["result"]=="refused" for r in rows)
        report[k]=dict(sha256=digest,refused=len(rows),seed=1)
    return report

if __name__=="__main__":
    path=Path("evidence.json")
    data=json.loads(path.read_text())
    data["rung2"]["kmutate"]=inspect()
    path.write_text(json.dumps(data,indent=2)+"\n")
