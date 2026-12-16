"""Refuse incomplete Laser test entries, including unsuccessful mutations."""
from collections import Counter


def complete(data,path):
    if data["test_report_version"]!=2 or data["entry_errors"] or len(data["entries"])!=1:
        raise ValueError(f"{path} expected one executable test file")
    entry=data["entries"][0]
    if entry["path"]!=str(path) or entry["status"]!="complete":
        raise ValueError(f"{path} did not complete: {entry.get('error') or entry['status']}")
    statuses=Counter(t["status"] for t in entry["tests"])
    if (not statuses or set(statuses)-{"passed","failed"}
            or any(statuses[k]!=data[k] for k in ("passed","failed"))):
        raise ValueError(f"{path} incomplete test results")
    if data["ok"]!=(data["failed"]==0):
        raise ValueError(f"{path} inconsistent success status")
    return data
