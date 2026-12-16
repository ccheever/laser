"""Check kmutate's report against each exact, reviewed equivalent change."""
from collections import Counter
from pathlib import Path
import csv
import hashlib
import json
import os
import sys
import re
import subprocess
import tempfile


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def identity(row):
    return tuple(row[k] for k in ("file", "line", "was", "became"))


def digest(data):
    return hashlib.sha256(data).hexdigest()


def fingerprint(name, suite, fast, out, api):
    """Hash what both stages actually hand to K, including transitive imports."""
    data={"suite":digest(suite.encode()), "fast":digest(fast.encode())}
    pending=[suite,fast]
    while pending:
        for module in re.findall(r'^from "(\w+\.lsrk)" import ',pending.pop(),re.M):
            if module not in data:
                src=(out/module).read_bytes()
                data[module]=digest(src)
                pending.append(src.decode())
    paths=["check.sh","oracle/check.py","oracle/joincheck.py","oracle/linked.py",
           "oracle/consumer.py","oracle/mutate.sh","oracle/vectors.txt","SOURCES","CONSUMERS"]
    if name in ("handoff.lsrk","dispatch.lsrk"):
        paths.extend(["../oracle/groups.py","../oracle/run.py","../oracle/imports.py"])
    for path in paths:
        data[path]=digest((api/"jobs"/path).read_bytes())
    return data


def provenance(name):
    pin=(Path("../oracle/compiler-pin")).read_text().strip()
    assert pin==(os.environ.get("K_PIN") or os.environ.get("LASER_PIN") or pin)
    with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
        env=dict(os.environ,LA_FAULT=name,CARGO_TARGET_DIR=tmp)
        inputs=json.loads(subprocess.check_output(["./check.sh","fingerprint"],env=env))
    key=json.dumps([pin,name,inputs],sort_keys=True).encode()
    return dict(compiler=pin,inputs=inputs,inputs_sha256=digest(key))


def verify_context(name,record,actual):
    # The lead changed the full joined program at 2eb275736a. Keep the
    # measured sample and pin. Verify the precise transition independently
    # of the original key, including the unchanged fixed-test closure.
    if actual==record: return
    context=json.loads(Path("oracle/integration-inputs.json").read_text())[name]
    assert context["recorded"]==record["inputs_sha256"]
    assert context["current"]==actual["inputs_sha256"]
    assert set(context["changes"])<={"oracle/linked.py","../oracle/groups.py","suite","calculations.lsrk"}
    old=record["inputs"]
    key=json.dumps([record["compiler"],name,old],sort_keys=True).encode()
    assert digest(key)==context["recorded"]
    current={**old,**context["changes"]}
    assert current["fast"]==old["fast"]
    assert actual==dict(record,inputs=current,inputs_sha256=context["current"]),name


def verify():
    equivalent=Counter(r["file"] for r in read(Path("mutation-survivors.tsv")))
    refreshed=[]
    for manifest,ledger in [("SOURCES","mutations.json"),("CONSUMERS","seam-mutations.json")]:
        results=json.loads((Path("oracle")/ledger).read_text())
        assert set(results)==set(Path(manifest).read_text().split())
        for name,record in results.items():
            assert digest(Path(name).read_bytes())==record["sha256"],name
            assert record["equivalent"]==equivalent[name]==record["seeded"]-record["refused"],name
            path=Path("oracle/sweeps")/(name+".tsv")
            if "inputs" in record:
                verify_context(name,record,inspect(name,path))
                refreshed.append(name)
            elif path.exists():
                # Earlier runs retain their original pin and aggregate key.
                assert counts(name,path)=={k:record[k] for k in ("seeded","refused","equivalent")},name
    from owner_sweep import verify_owners
    verify_owners()
    assert set(equivalent)<={str(p) for p in Path("owners").glob("*.lsrk")}|set((Path("SOURCES").read_text()+Path("CONSUMERS").read_text()).split())
    required={"checkpoint.lsrk","cold.lsrk","native.lsrk","handoff.lsrk","dispatch.lsrk"}
    assert required<=set(refreshed),("missing sweep keys",required-set(refreshed))
    print("Verified sweep inputs",sorted(refreshed))


def counts(name,path):
    rows = read(path)
    expected_count = 30 if name == "deterministic.lsrk" else 40
    assert len(rows) == expected_count and all(r["file"] == name for r in rows)
    source = Path(name).read_text().splitlines()
    for record in rows:
        assert source[int(record["line"])-1].strip().startswith(record["source"].strip()), record
    counts = Counter(r["result"] for r in rows)
    assert not counts.keys() - {"refused", "SURVIVED"}, counts
    survived = Counter(identity(r) for r in rows if r["result"] == "SURVIVED")
    expected = Counter(identity(r) for r in read(Path("mutation-survivors.tsv")) if r["file"] == name)
    assert survived == expected, (survived, expected)
    return dict(seeded=len(rows), refused=counts["refused"], equivalent=counts["SURVIVED"])


def inspect(name,path=None):
    if path is None:
        path=Path(os.environ["CARGO_TARGET_DIR"])/"layout-jobs"/(name+".tsv")
    return dict(**counts(name,path),**provenance(name),tsv_sha256=digest(path.read_bytes()),
                sha256=digest(Path(name).read_bytes()))


if __name__ == "__main__":
    files = Path("SOURCES").read_text().split()
    consumers = Path("CONSUMERS").read_text().split()
    result = {name: inspect(name) for name in sys.argv[1:] or files+consumers}
    target=Path(os.environ["CARGO_TARGET_DIR"])/"layout-jobs"
    for manifest,output in [(files,"mutations.json"),(consumers,"seam-mutations.json")]:
        if set(manifest) & set(result):
            subset=json.loads((Path("oracle")/output).read_text())
            subset.update({name:result[name] for name in manifest if name in result})
            (target/output).write_text(json.dumps(subset,indent=2,sort_keys=True)+"\n")
    print(json.dumps(result,indent=2,sort_keys=True))
