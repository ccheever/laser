"""Compare unfiltered Cargo runs without masking partial or failed invocations."""
from collections import Counter
import hashlib
import json
import re
import subprocess

from group_runner import evidence, repo, target


def inventory(log, step):
    text = log.read_text()
    rows = Counter(re.findall(r"^test (.*?) \.\.\. (ok|ignored|FAILED)\b", text, re.M))
    totals = Counter()
    for (_, status), n in rows.items():
        totals[status] += n
    contract, dependent = step["contract"], step["exact-agent-mcp"]
    assert contract["passed"] and dependent["passed"] and not step["missing_cases"]
    for status, key in (("ok", "passed"), ("ignored", "ignored"), ("FAILED", "failed")):
        assert totals[status] == contract[key] + dependent[key], (log.name, totals)
    failed = sorted(name for (name, status), n in rows.items() if status == "FAILED" for _ in range(n))
    assert failed == sorted(step["failures"])
    assert step["exit"] == (101 if failed else 0)
    assert not re.search(r"^error: (?:could not compile|test failed,.*\n\s*Caused by:)", text, re.M)
    return rows


def compare(report, directory, status):
    assert report["integration_groups"] == ["grants"]
    assert all(report[k] == evidence[k] for k in ("compiler_pin", "exact3_pin"))
    stages = report["rungs"]["3"]
    assert [s["name"] for s in stages] == ["stock", "reference_suite", "install", "adapter_suite"]
    stock, reference, install, adapter = stages
    assert stock["exit"] == install["exit"] == 0
    failed = [s["name"] for s in stages if s["exit"]]
    assert report["failed_steps"] == failed and status == int(bool(failed))
    assert not any(report["integration_delta"].values()), report["integration_delta"]
    entries = []
    for step in (reference, adapter):
        rows = inventory(directory / (step["name"] + ".log"), step)
        assert all(rows[name, "ok"] for name in report["required_cases"])
        entries.append(rows)
    a, b = entries
    assert a == b, (a-b, b-a)
    for name in ("contract", "exact-agent-mcp"):
        assert reference[name] == adapter[name]
    return dict(matched=sum(a.values()), required=len(report["required_cases"]),
                outcomes_sha256=hashlib.sha256(json.dumps(sorted(a.items())).encode()).hexdigest(),
                shared_failures=len(reference["failures"]), cargo_passed=not failed,
                driver_exit=status, failed_steps=failed)


def integrate():
    directory = target / "contract-check"
    path = directory / "suites.json"
    path.unlink(missing_ok=True)
    result = subprocess.run(["python3", "-u", "oracle/check.py", "--suites", "grants"], cwd=repo.parent)
    report = json.loads(path.read_text())
    evidence["rungs"]["3"] = report["rungs"]["3"]
    for key in ("integration_groups", "integration_delta", "integration_tmpdir",
                "integration_target", "required_cases"):
        if key in report:
            evidence[key] = report[key]
    summary = compare(report, directory, result.returncode)
    evidence["integration_comparison"] = summary
    print("Matching outcomes", summary, flush=True)
