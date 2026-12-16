"""Count the unmodified tests by their defining file and compare full runs."""
from pathlib import Path
import json
import os
import re


def assigned(log):
    result = {}
    for row in Path("coverage.csv").read_text().splitlines()[2:]:
        rel = row.split(",")[0]
        src = (Path(os.environ["RUST_TREE"])/rel).read_text()
        names = re.findall(r'^#\[test\]\n(?:#\[ignore[^\n]*\]\n)?fn (\w+)\(', src, re.M)
        prefix = ""
        if "/src/" in rel:
            prefix = "state::tests::" + ("audit_regressions::" if "audit_regressions" in rel else "")
        cases = {}
        for name in names:
            match = re.search(r"^test "+re.escape(prefix+name)+r" \.\.\. (ok|ignored|FAILED)", log, re.M)
            cases[name] = match[1] if match else "unaccounted"
        assert len(cases) == len(names) > 0
        result[rel] = cases
    return result


def finalize(dest, report):
    for phase, label in (("stock", "control"), ("rung3", "adapted")):
        output = (dest/(label+"-exact-session.log")).read_text()
        report[phase]["assigned"] = assigned(output)
        for path, cases in report[phase]["assigned"].items():
            print(phase, path, {k:list(cases.values()).count(k) for k in set(cases.values())})
    from collections import Counter
    all_new = {}
    for phase in ("stock","rung3"):
        for cases in report[phase]["assigned"].values():
            assert "unaccounted" not in cases.values()
    ok = True
    for package in ("exact-session", "exact-session-host-engine"):
        before = report["stock"][package]
        after = report["rung3"][package]
        after["new_failures"] = sorted((Counter(after["cases_failed"])-Counter(before["cases_failed"])).elements())
        after["missing_failures"] = sorted((Counter(before["cases_failed"])-Counter(after["cases_failed"])).elements())
        for result in (before,after):
            assert result["exit"] == (101 if result["failed"] else 0), (package,result["exit"])
        assert after["passed"]+after["failed"] == before["passed"]+before["failed"]
        assert after["ignored"]==before["ignored"]
        if after["new_failures"]:
            all_new[package] = after["new_failures"]
            ok = False
    report["rung3"]["new_failures"]=all_new
    report["rung3"]["status"] = "no new failures" if ok else "regression"
    report["rung3"]["scope"] = "Partial replacement. The Rust engine, typed storage, codecs and replay driver remain."
    Path("evidence.json").write_text(json.dumps(report, indent=2)+"\n")
    if not ok:
        raise SystemExit("Linked suite introduced failures. See evidence.json for both controls.")
    # Each replayed test must drive a resident decision in its own process.
    # A digest computed by the constructor alone cannot establish replay.
    import csv
    decisions = {"ses_resident_advance", "ses_resident_checkpoint",
                 "ses_resident_holder", "ses_resident_file_check"}
    with Path("coverage.csv").open() as source:
        for row in csv.DictReader(source):
            if row["status"] != "replayed":
                continue
            path = row["rust_path"]
            cases = report["rung3"]["assigned"][path]
            hits = report["rung3"]["case_hits"][path]
            assert report["stock"]["assigned"][path] == cases
            assert set(hits) == set(cases) and set(cases.values()) == {"ok"}, path
            for name, bindings in hits.items():
                assert decisions.intersection(bindings), (path, name, bindings)
