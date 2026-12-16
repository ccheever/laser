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
    ok = True
    for package in ("exact-session", "exact-session-host-engine"):
        before = report["stock"][package]
        after = report["rung3"][package]
        after["new_failures"] = sorted(set(after["cases_failed"])-set(before["cases_failed"]))
        after["missing_failures"] = sorted(set(before["cases_failed"])-set(after["cases_failed"]))
        ok &= after["exit"] == 0 and after["passed"] > 0 and not after["failed"]
    report["rung3"]["status"] = "suites passed" if ok else "failed"
    report["rung3"]["scope"] = "Partial replacement. The Rust engine, typed storage, codecs and replay driver remain."
    Path("evidence.json").write_text(json.dumps(report, indent=2)+"\n")
    if not ok:
        raise SystemExit("The unfiltered integration suite failed. See evidence.json for both controls.")
