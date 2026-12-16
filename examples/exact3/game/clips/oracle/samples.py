"""Validate the retained per-file sample ledger separately from the new
targeted mutations. Only an identical complete input digest is current."""
from pathlib import Path
import csv,hashlib,json,os,re,subprocess

def sha(data):
    return hashlib.sha256(data).hexdigest()

def inputs(root, pin):
    paths=[*root.glob("*.lsrk"), *root.glob("*modules"), *root.glob("vendor/**/*")]
    paths.extend(root/"oracle"/name for name in
                 ("vectors.txt","mutate.py","replay.lsrk","source.py","model_tests.py"))
    files={str(p.relative_to(root)):sha(p.read_bytes()) for p in paths if p.is_file()}
    return sha(json.dumps([pin,files],sort_keys=True).encode())

def verify():
    root=Path.cwd()
    manifest=json.loads(Path("oracle/samples.json").read_text())
    version=subprocess.check_output([os.environ["LASER"],"--version"],text=True)
    pin=re.search(r"git=([a-f0-9]{40})",version)[1]
    if os.environ.get("K_PIN",pin)!=pin or inputs(root,pin)!=manifest["checkout_sha256"]:
        raise RuntimeError("K compiler, source, shared files or replay inputs changed. Review mutation records.")
    pins=list(csv.DictReader(Path("oracle/mutation-pins.tsv").open(),delimiter="\t"))
    rows=manifest["samples"]
    assert len(pins)==len(rows) and set(rows)=={p.name for p in root.glob("*.lsrk")}
    current=[]
    for item in pins:
        name=item["file"]
        row=rows[name]
        sample=Path("oracle")/("kmutate-"+Path(name).stem+".tsv")
        if (item["compiler_pin"]!=row["pin"] or sha(Path(name).read_bytes())!=row["source_sha256"]
                or sha(sample.read_bytes())!=row["sample_sha256"]):
            raise RuntimeError("changed mutation sample or source for "+name)
        if row["inputs_sha256"]==manifest["checkout_sha256"] and row["pin"]==pin:
            current.append(name)
    return dict(current=current,retained=len(pins)-len(current),inputs_sha256=manifest["checkout_sha256"])

if __name__=="__main__":
    print("Mutation provenance",verify())
