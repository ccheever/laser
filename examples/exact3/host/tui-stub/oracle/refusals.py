"""Retain a failed K test only for the identical replay and injected edit."""
from hashlib import sha256
import json
from pathlib import Path


def digest(raw):
    return sha256(raw).hexdigest()


def verify(data, implementation, prefix, tests, edits, scripts, run_fault):
    # This gate runs after the original vectors have passed. Each edited
    # program must also compile and finish all three arms with a test failure.
    root = Path(__file__).resolve().parent.parent
    previous = Path("evidence.json")
    saved = json.loads(previous.read_text()) if previous.is_file() else {}
    key = str(implementation.resolve().relative_to(root))
    code = implementation.read_text()
    edits = [list(pair) for pair in edits]
    assert 0 < len(edits) <= 40
    assert all(a != b and code.count(a) == 1 for a, b in edits)
    inputs = {k: data[k] for k in ("compiler", "rust", "rustc", "host")}
    inputs.update(source=digest(code.encode()), joined=digest(prefix.encode()),
                  tests=digest(tests.encode()), edits=edits)
    # The prefix includes all inlined provider modules. The imports in
    # these focused projects resolve only to the frozen descriptor file.
    files = ("types.lsrk", "oracle/refusals.py", "oracle/laser_test.py", *scripts)
    inputs["files"] = {p: digest((root / p).read_bytes()) for p in files}
    existing = saved.get("seeded_faults", {}).get(key, {})
    trials = existing.get("trials", [])
    if (existing.get("inputs") == inputs and len(trials) == len(edits)
            and all(t.get("exit") == 1 and t.get("edit") == pair
                    and t.get("command", "").startswith("laser test ")
                    for t, pair in zip(trials, edits))):
        print(f"{key} verified {len(edits)} recorded refusals", flush=True)
    else:
        trials = []
        for old, new in edits:
            run_fault(prefix + code.replace(old, new) + tests, old, new)
            record = data["commands"][-1]
            assert record["exit"] == 1
            trials.append(dict(edit=[old, new], command=record["command"], exit=1))
    data.setdefault("seeded_faults", {})[key] = dict(inputs=inputs, trials=trials)
    return len(trials)
