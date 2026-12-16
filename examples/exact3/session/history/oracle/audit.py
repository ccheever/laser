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


def compare_suites(data):
    a,b=data["stock"],data["rung3"]
    for pkg in ("exact-session","exact-session-host-engine"):
        stock,linked=a[pkg],b[pkg]
        for key in ("passed","failed","ignored","cases_failed","assigned","exit"):
            assert linked.get(key)==stock.get(key),(pkg,key)
        assert stock["passed"] and bool(stock["exit"])==bool(stock["failed"])
        assert len(stock["cases_failed"])==stock["failed"]
        assert linked["matches_stock"] and linked["bindings"]
    for key in ("exit","passed","cases"):
        assert a["dialogs"][key]==b["dialogs"][key],key
    for arm in (a,b):
        dialogs=arm["dialogs"]
        passed=all(arm[p]["exit"]==0 for p in ("exact-session","exact-session-host-engine"))
        assert arm["ok"] is (passed and dialogs["exit"]==0 and dialogs["passed"]==2)
        if dialogs["exit"]:
            assert "error[E0433]: cannot find type `Interim`" in dialogs["output"]
            control=arm["constructor_control"]
            assert control["exit"] and all(error in control["output"] for error in
                ("expected journal publication","expected a field publication"))
        else:
            assert dialogs["passed"]==2
    assert record_text(a)==record_text(b)
    expected={case for file,cases in a["exact-session"]["assigned"].items()
              if not file.endswith("dialog_replay_tests.rs") for case in cases}
    assert set(b["individual"])==expected


def audit(data=None):
    if data is None:
        data=json.loads(Path("evidence.json").read_text())
        assert data["parity"] is True
    compare_suites(data)
    from publication import CONTROLS
    import sweeps
    assert data["rung1"]["sweeps"]==sweeps.verify(data["compiler_pin"])
    assert data["publication_controls"]==CONTROLS
    portable=data["rung2"]
    import generated
    generated.verify(portable["generated"],1_000_000)
    assert set(portable["generated"]["wrong_answers"])=={"ses_history_report","ses_record"}
    print("Generated",portable["generated"])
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
    import gates
    required=gates.required()
    assert required and set(b["bypass_rejected"])==required
    print("Runtime binding bypasses rejected",len(required))
    expected={row.split("\t")[1] for row in gates.MANIFEST.read_text().splitlines()}-{"message","capture"}
    assert set(b["substitution_rejected"])==expected and len(expected)==b["substitution_entries"]
    assert all(item["missing"] for item in b["substitution_rejected"].values())
    print("Stock body substitutions rejected",len(expected))
    for case,observed in b["individual"].items():
        matches=[cases[case] for cases in a["exact-session"]["assigned"].values() if case in cases]
        assert matches==[observed["result"]],case
        assert observed["result"]!="ok" or observed["exit"]==0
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
