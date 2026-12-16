"""Run both complete packages even when the pinned reference fails."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import runpy
from stock import environment,prepare,integration
from fingerprint import records,validate

PACKAGES=("exact-session","exact-session-verify")


def driver_cases(report,stock,adapted,tests):
    names=sorted(re.findall(r"#\[test\]\s*fn (\w+)\(",tests))
    prefix="test_driver::tests::"
    seen={}
    for kind,data in (("stock",stock),("rung3",adapted)):
        session=data["exact-session"]
        failed=[s[len(prefix):] for s in session["cases_failed"] if s.startswith(prefix)]
        passed=session["driver_cases"]
        seen[kind]=dict(passed=len(passed),failed=failed,all_ran=sorted(passed+failed)==names)
    report["driver_tests"]=dict(expected=len(names),**seen)
    return bool(names) and all(run["all_ran"] for run in seen.values())


def compare(report,stock,adapted):
    for kind,data in (("stock",stock),("rung3",adapted)):
        for name in PACKAGES:
            assert name in data
        report[kind]=data
        data["ok"]=all(not data[n]["exit"] and data[n]["passed"]>0 for n in PACKAGES) and "build_failure" not in data
    for name in PACKAGES:
        a=Counter(stock[name]["cases_failed"])
        b=Counter(adapted[name]["cases_failed"])
        adapted[name]["only_with_k"]=sorted((b-a).elements())
        adapted[name]["only_in_stock"]=sorted((a-b).elements())
    # Keep the real suite statuses. Only a named assertion failure is
    # comparable. Compilation, a missing target or an abort cannot match.
    def ran(data):
        if "build_failure" in data or "harvest_failure" in data:
            return False
        for name in PACKAGES:
            r=data[name]
            if not r["passed"] or len(r["cases_failed"])!=r["failed"]:
                return False
            if r["exit"]!=(101 if r["failed"] else 0): return False
        return True
    equal=ran(stock) and ran(adapted) and stock["tests_sha256"]==adapted["tests_sha256"]
    for name in PACKAGES:
        a,b=stock[name],adapted[name]
        equal=equal and not b["only_with_k"] and not b["only_in_stock"]
        equal=equal and all(a.get(k)==b.get(k) for k in ("passed","ignored","nested"))
    report["package_parity"]=equal
    return equal


def vectors(report,stock,adapted):
    frozen=Path("oracle/sessions.jsonl").read_text()
    data=[json.loads(line) for line in frozen.splitlines()]
    assert data and all(len(x) in (2,6) for x in data)
    report["session_vectors"]=dict(rows=len(data),sha256=hashlib.sha256(frozen.encode()).hexdigest(),
        stock_matches=stock==frozen,adapted_matches=adapted==frozen)
    return stock==adapted==frozen


def packages(run,tree,src,dest):
    provider=prepare(src,tree)
    if dest:
        runpy.run_path("oracle/adapter/link.py")["install"](tree,dest)
    case="session/src/test_driver_tests.rs"
    original=src/case
    assert original.read_bytes()==(tree/case).read_bytes()
    oracle=run("cargo","run","--offline","--locked","-p","exact-session","--example","driver_harvest",cwd=tree,check=False)
    counts=integration(run,tree)
    counts.update(browser=provider,tests_sha256=hashlib.sha256(original.read_bytes()).hexdigest())
    if oracle.returncode:
        counts["harvest_failure"]=oracle.stderr[-4000:]
    return counts,oracle.stdout


def finish(report,reference,actual,tests):
    stock,before=reference
    adapted,after=actual
    sweep=records()
    report["mutation_inputs"]=validate()
    report["sampled_mutations"]=dict(command="python3 oracle/sweep.py",seed=5,
        max_per_file=40,jobs=2,equivalent=sum(r["result"]=="SURVIVED" for r in sweep),
        sampled=len(sweep),refused=sum(r["result"]=="refused" for r in sweep),
        sha256=hashlib.sha256(Path("oracle/mutations.tsv").read_bytes()).hexdigest())
    complete=driver_cases(report,stock,adapted,tests)
    passed=compare(report,stock,adapted)
    same=vectors(report,before,after)
    report["check_passed"]=passed and same and complete
    report["rung3_passed"]=report["check_passed"] and stock["ok"] and adapted["ok"]
    print("Package parity",passed,"vectors",same,"driver inputs",complete,"rung 3",report["rung3_passed"])
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    if not (passed and same and complete and sweep): raise SystemExit(1)
