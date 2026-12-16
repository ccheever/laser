"""Verify each focused fault against its exact staged K, test subset and replacement."""
import hashlib
import json
import os
from pathlib import Path
import sys

import focus


def checksum(entries):
    data = json.dumps(entries, sort_keys=True, separators=(",", ":")).encode()
    return hashlib.sha256(data).hexdigest()


def save(path, entries):
    payload = dict(exact3=os.environ["EXACT3_PIN"], refused=entries)
    path.write_text(json.dumps(dict(**payload, sha256=checksum(payload)), indent=2) + "\n")


def verify(work, faults, refresh):
    selected = sys.argv[2:] if refresh else []
    if refresh and (len(selected) != 1 or selected[0] not in [f+".lsrk" for f, _ in focus.suites.values()]):
        sys.exit("seed requires exactly one changed pacing module, including .lsrk")
    results = {}
    for key, (module, _) in focus.suites.items():
        path = Path("oracle/seeded", module+".json")
        root, hashes, _ = focus.stage(work, key)
        source = (root/(module+".lsrk")).read_text()
        if selected and selected[0] != module+".lsrk":
            continue
        if refresh:
            save(path, refresh(key))
        payload = json.loads(path.read_text())
        digest = payload.pop("sha256")
        assert digest == checksum(payload) and payload["exact3"] == os.environ["EXACT3_PIN"], module
        entries = payload["refused"]
        expected = {}
        for before, after in faults:
            if before not in source:
                continue
            assert source.count(before) == 1 and before != after
            name = before+" -> "+after
            entry = entries[name]
            assert entry["stage"] in (("fast.lsrk", "cases.lsrk") if key in ("slot", "owner") else ("cases.lsrk",))
            assert type(entry["failed"]) is int and entry["failed"] > 0
            mutant = hashlib.sha256(source.replace(before, after).encode()).hexdigest()
            expected[name] = dict(module=module, stage=entry["stage"], failed=entry["failed"],
                                  mutant_sha256=mutant, **hashes)
        assert 0 < len(expected) <= 40 and entries == expected, "stale pacing controls for "+module
        assert results.keys().isdisjoint(entries)
        results.update(entries)
    assert selected or len(results) == len(faults)
    return results
