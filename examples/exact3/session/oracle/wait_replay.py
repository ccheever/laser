"""Run the waits writer's checks with its recorded, unchanged kmutate sample."""
import csv
import hashlib
import json
from pathlib import Path
import sys


def inputs(root):
    # Include the vectors, replay builders, vendor closure, independent
    # audit, mutation ledger, survivor explanations and shared records.
    manifest={"types.lsrk":hashlib.sha256((root.parent/"types.lsrk").read_bytes()).hexdigest()}
    for path in sorted(root.rglob("*")):
        if path.is_file() and path.suffix not in (".md",".pyc") and path!=root/"evidence.json":
            manifest[str(path.relative_to(root))]=hashlib.sha256(path.read_bytes()).hexdigest()
    return hashlib.sha256(json.dumps(manifest,sort_keys=True).encode()).hexdigest()


def main():
    root=Path.cwd()
    sys.path.insert(0,str(root/"oracle"))
    import check
    import mutate
    digest=inputs(root)
    if digest!=FROZEN:
        raise ValueError("waits inputs changed, refresh its mutation evidence first")
    with open("oracle/mutations.tsv") as f:
        rows=list(csv.DictReader(f,delimiter="\t"))
    counts=mutate.summarize(rows)
    assert sum(c["seeded"] for c in counts.values())==293
    assert sum(c["refused"] for c in counts.values())==291
    assert inputs(root)==digest
    print("Verified unchanged waits sample",counts,flush=True)
    # The writer's build, 14 targeted mutations, Rust comparison and
    # integration gate run afresh. Only the sample above is carried.
    sys.argv=["oracle/check.py","build"]
    check.main()
    libs=json.loads((check.d/"triple.json").read_text())["dependencies"]
    external=json.loads(check.run("python3","oracle/audit.py").splitlines()[-1])
    assert external==[f"M{i:02}" for i in range(1,15)]
    check.capture("mutants",dict(files=counts,seed=41,audit_refused=external,
                  recorded=dict(inputs=digest,ledger="waits/oracle/mutations.tsv",
                                compiler="335a4d4504eec71fe52b2eec6c4cfcbad0c7b039")))
    check.runtime(Path(check.env["RUST_TREE"]).resolve(),libs)
    check.save()


# Inputs of the lead's update 6 reproduction in ecd0d75589.
FROZEN="a512ea26dbda892fb556645ea9ad55e727a540d97b2f4fe805732853cfb59516"


if __name__=="__main__":
    main()
