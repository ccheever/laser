"""Check published totals against test targets, failed walks and binding calls."""
import ast
import csv
from hashlib import sha256
import json
from pathlib import Path
import re


def record_text(section):
    # The regression is the first assertion in the notes walk. A matching
    # failed name alone would miss changes in the record it actually saw.
    log=section["exact-session"].get("output","")
    if "---- record_cli stdout ----" not in log:
        return None
    error=log.split("---- record_cli stdout ----",1)[1]
    text=error.split('Err(("the record, whole", ',1)[1].splitlines()[0]
    return ast.literal_eval(text[:-2])


def audit():
    data=json.loads(Path("evidence.json").read_text())
    portable=data["rung2"]
    raw=Path("oracle/vectors.jsonl").read_bytes()
    assert sha256(raw).hexdigest()==portable["sha256"]
    n=len(raw.splitlines())
    assert portable["vectors"]==n
    n+=Path("oracle/portable.lsrk").read_text().count("pub fn test_")
    assert n==portable["passed"]==portable["wasm"]
    assert len(portable["rejected"])==len(Path("oracle/seeds.tsv").read_text().splitlines())
    a,b=data["stock"],data["rung3"]
    assert record_text(a)==record_text(b)
    if record_text(a):
        print("Identical first record in failing notes walks",len(record_text(a)),"characters")
    for pkg in ["exact-session","exact-session-host-engine"]:
        assert b[pkg]["matches_stock"] and b[pkg]["bindings"]
    required=set(re.findall(r"k::(ses_\w+)\(", "".join(p.read_text() for p in Path("oracle/adapter").glob("*.rs"))))
    assert required and set(b["bypass_rejected"])==required
    print("Runtime binding bypasses rejected",len(required))
    with Path("coverage.csv").open() as f:
        rows=list(csv.DictReader(f))
    assert len({r["rust_path"] for r in rows})==len(rows)==10
    assert sum(int(r["rust_lines"]) for r in rows)==2201
    assert len(b["walks"])==len(a["walks"])==12
    for name,entry in b["walks"].items():
        assert entry["matches_stock"] and "ses_record" in entry["bindings"]
        assert all(entry[k]==v for k,v in a["walks"][name].items())
    for r in rows:
        assert all(Path(k).is_file() for k in r["k_paths"].split())
        if r["kind"]=="src":
            assert r["status"]=="partial" and r["rung"]=="2"
            continue
        cases=b["exact-session"]["assigned"][r["rust_path"]]
        passed=all(s=="ok" and b["individual"][case]["result"]=="ok"
                   and b["individual"][case]["exit"]==0 and (b["individual"][case]["bindings"] or case in b["walks"])
                   for case,s in cases.items())
        assert (r["status"]=="replayed")==passed,r["rust_path"]
        assert r["rung"]==("2" if passed else "0")
    for level in ("0","1","2","3"):
        selected=[r for r in rows if r["rung"]==level]
        print("Rung",level,len(selected),"paths",sum(int(r["rust_lines"]) for r in selected),"lines")
    print("Strict integration passed",b["ok"])


if __name__=="__main__":
    audit()
