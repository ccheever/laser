"""Bind the recorded mobile sweeps to the exact K graph, tests and compiler."""
import collections, csv, hashlib, json, os, re, sys
from pathlib import Path

s=Path(os.environ["S"])
root=Path("oracle/column-sweeps")
record=sys.argv[1:]==["--record"]
assert record or not sys.argv[1:]

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))

def key(row):
    return tuple(row[k] for k in ("file","line","was","became"))

inputs=list(Path(".").glob("*.lsrk"))
inputs += [p for p in Path("vendor").rglob("*") if p.is_file()]
inputs += list(Path("shared").glob("*.lsrk"))
inputs += [Path("shared/join.sh"),Path("shared/join_columns.sh")]
inputs += [p for p in Path("oracle").glob("column*") if p.is_file()]
inputs += [Path("oracle")/name for name in ("env.sh","join.sh","vectors.jsonl.gz","settled_test.lsrk")]
inputs += [root/"mutation-survivors.tsv",root/"followup.txt"]
report={"compiler_pin":(s/"route-pin").read_text().strip(),"seed":1,"jobs":2,"max":40,
        "inputs_sha256":{str(p):digest(p) for p in sorted(inputs)},"files":{}}
follow=(root/"followup.txt").read_text().splitlines()
if record:
    assert follow==(s/"columns-km/followup.txt").read_text().splitlines()
    assert f"{len(follow)+3}/{len(follow)+3} passed" in (s/"columns/followup.log").read_text()
witnesses=collections.Counter()
seen=set()
for entry in follow:
    line,i,kind=re.fullmatch(r"settled-(\d+) m(\d+) refused by test_route_column_(header|request)",entry).groups()
    assert int(i)<40 and i not in seen and (int(line)<=21)==(kind=="header")
    seen.add(i)
    witnesses[line]+=1
equivalents=collections.Counter()
for row in rows(root/"mutation-survivors.tsv"):
    assert row["reason"].strip()
    equivalents[key(row)]+=1
for name in ("columns","settled"):
    source=Path(f"shared/{name}.lsrk")
    path=root/f"{name}.tsv"
    if record:
        assert path.read_bytes()==(s/"columns-km"/path.name).read_bytes()
    lines=source.read_text().splitlines()
    results=rows(path)
    assert len(results)==40
    initial=extra=0
    for row in results:
        assert row["file"]==str(source) and row["source"]==lines[int(row["line"])-1].strip()
        assert row["result"] in ("SURVIVED","refused")
        if row["result"]=="refused":
            initial+=1
        elif equivalents[key(row)]:
            equivalents[key(row)]-=1
        else:
            assert name=="settled" and witnesses[row["line"]]>0,row
            witnesses[row["line"]]-=1
            extra+=1
    report["files"][str(source)]={"result_sha256":digest(path),"initial_refusals":initial,
                                 "followup_refusals":extra,"equivalent":40-initial-extra}
assert not any(witnesses.values()) and not any(equivalents.values())
manifest=root/"manifest.json"
if record:
    manifest.write_text(json.dumps(report,indent=2)+"\n")
assert report==json.loads(manifest.read_text()),"stale column inputs, results or compiler pin"
same=sum(f["equivalent"] for f in report["files"].values())
print(80,"seeded,",80-same,"refused,",same,"equivalent, hashes verified")
