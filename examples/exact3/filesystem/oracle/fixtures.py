"""Normalize fixture paths and deduplicate large, repeated Base64 values."""
import hashlib
import json
import re
import sys
from pathlib import Path


def snapshot(source):
    payloads = {}

    def intern(value):
        if isinstance(value, dict):
            return {re.sub(r"\.tmp-[0-9]+-", ".tmp-PID-", k): intern(v) for k, v in value.items()}
        if isinstance(value, list):
            return [intern(x) for x in value]
        if isinstance(value, str) and len(value) > 512:
            key = hashlib.sha256(value.encode()).hexdigest()
            payloads[key] = value
            return {"base64_text": key}
        return value

    cases = []
    for line in source.read_text().splitlines():
        case = json.loads(line)
        if case.get("race"):
            continue
        if case.get("reads"):
            case["request"]["root"] = "$fixture"
        cases.append(json.dumps(intern(case), sort_keys=True, separators=(",", ":")))
    return "\n".join(cases)+"\n", json.dumps(payloads, sort_keys=True, indent=2)+"\n"


def requests(cases):
    # The committed images are Linux observations. In particular the
    # volume decides whether the long s or Kelvin sign aliases a name.
    for line in cases.splitlines():
        case = json.loads(line)
        yield tuple(case.get(k) for k in ("case", "request", "reads", "lock"))


def verify(source):
    cases, payloads = snapshot(source)
    saved = Path("oracle/cases.jsonl").read_text()
    assert list(requests(cases)) == list(requests(saved)), "Rust requests changed"
    if sys.platform == "linux":
        assert cases == saved, "Linux Rust cases changed"
    assert payloads == Path("oracle/payloads.json").read_text(), "Rust bytes changed"
    print(len(cases.splitlines()), "stock requests verified on", sys.platform)
