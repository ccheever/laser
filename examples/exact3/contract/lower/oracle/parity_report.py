"""Require every named K case on each arm of a version 2 Laser test run."""
import json


def parity_report(output, path, names):
    report=json.loads(output)
    if report.get("test_report_version")!=2 or report.get("ok") is not True:
        raise ValueError(f"{path}: missing or unsuccessful Laser test report")
    entries=report["entries"]
    if len(entries)!=1 or entries[0]["path"]!=path or entries[0]["status"]!="complete":
        raise ValueError(f"{path}: missing, extra or invalidated test file")
    tests=entries[0]["tests"]
    if not names or sorted(x["name"] for x in tests)!=sorted(names):
        raise ValueError(f"{path}: test list differs from the intended suite")
    if (report["entry_errors"] or report["failed"] or report["failures"]
            or report["passed"]!=len(names) or any(t["status"]!="passed" for t in tests)
            or set(report["arms"])!={"native-o3","native-asan-ubsan","pilot"}):
        raise ValueError(f"{path}: incomplete or failed native parity")
    return f'3-arm parity test {path}: {len(names)}/{len(names)} passed in {report["elapsed_ms"]} ms'
