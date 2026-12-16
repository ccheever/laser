"""Verify stored kmutate runs and the extra tests on their survivors."""
import collections
import csv
import hashlib
import json
import os
import sys
from pathlib import Path

s = Path(os.environ["S"])
root = Path("oracle/sweeps")
record = sys.argv[1:]==["--record"]
assert record or not sys.argv[1:]
files = ["runner.lsrk","codec.lsrk","table.lsrk","shared/route_table.lsrk"]
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))
def key(row):
    return tuple(row[k] for k in ("file","line","was","became"))

inputs = list(Path(".").glob("*.lsrk"))
inputs += [p for p in Path("vendor").rglob("*") if p.is_file()]
inputs += [Path("shared/route_table.lsrk"),Path("mutation-survivors.tsv")]
inputs += [Path("oracle")/p for p in (
    "env.sh join.sh km.sh km.py km-all.sh km-report.py forced.c replay.py vectors.jsonl.gz "
    "shared_builder.lsrk shared_import.lsrk guards.sh guards.lsrk followup.py "
    "mutate.py shared_mutate.py").split()]
inputs += [root/"named.txt",root/"shared.txt",Path("oracle/shared.sh"),Path("shared/join.sh"),
           Path("oracle/compare.py"),Path("oracle/forced.sh")]
pin=(s/"route-pin").read_text().strip()
report={"compiler_pin":pin,"seed":1,"jobs":2,"max":40,
        "inputs_sha256":{str(p):digest(p) for p in sorted(inputs)},
        "followup_sha256":digest(root/"followup.txt"),"files":{}}
follow=(root/"followup.txt").read_text().splitlines()
if record:
    assert follow==(s/"follow.log").read_text().splitlines()
    assert (s/"mutations.log").read_bytes()==(root/"named.txt").read_bytes()
    assert (s/"shared.log").read_bytes().endswith((root/"shared.txt").read_bytes())
survived=collections.Counter()
for file in files:
    stem=Path(file).stem
    path=root/(stem+".tsv")
    if record:
        assert path.read_bytes()==(s/"km"/path.name).read_bytes()
    lines=Path(file).read_text().splitlines()
    results=rows(path)
    assert len(results)==40
    initial=extra=0
    for row in results:
        assert row["file"]==file and row["source"]==lines[int(row["line"])-1].strip()
        assert row["result"] in ("SURVIVED","refused")
        if row["result"]=="refused":
            initial+=1
            continue
        witness="shared_edges" if file.startswith("shared/") else "runner_edges"
        label=stem+"-"+row["line"]+" refused by test_route_"+witness
        if label in follow:
            follow.remove(label)
            extra+=1
        else:
            survived[key(row)]+=1
    report["files"][file]={"result_sha256":digest(path),"initial_refusals":initial,
                          "followup_refusals":extra,"equivalent":40-initial-extra}
assert not follow
expected=collections.Counter()
for row in rows(Path("mutation-survivors.tsv")):
    assert row["reason"].strip()
    if row["file"] in files:
        expected[key(row)]+=1
assert expected==survived,(expected-survived,survived-expected)
manifest=root/"manifest.json"
if record:
    manifest.write_text(json.dumps(report,indent=2)+"\n")
assert report==json.loads(manifest.read_text()),"stale sweep inputs, pin or results"
total=len(files)*40
print(total,"seeded,",total-sum(survived.values()),"refused,",sum(survived.values()),"equivalent, hashes verified")
