"""Compare each vendored base file with the published snapshots, by content
(WORKAROUNDS.md R13). A vendored file must equal some published snapshot
byte for byte: the check prints the newest one it equals and fails when it
equals none, since an edited copy would be a private fork. A file older than
the newest snapshot is reported as stale; `check_base` returns the stale
names so the full check can fail on them, while the build still joins.

A standalone copy of the crate (a group's scratch copy) has no published
snapshots beside it. It is checked against the digests recorded in
oracle/base.json when the files were vendored."""
import hashlib, json, sys
from pathlib import Path


def digest(data):
    return hashlib.sha256(data).hexdigest()


def check_base(src):
    vendor = src / "vendor/base"
    recorded = json.loads((src / "oracle/base.json").read_text())
    label = (vendor / "SNAPSHOT").read_text().strip()
    assert label == recorded["snapshot"], (label, recorded["snapshot"])
    names = sorted(p.name for p in vendor.glob("*.lsrk"))
    assert names == sorted(recorded["files"]), names
    published = src.parents[1] / "base/snapshot"
    found = {"vendored": label, "files": {}, "stale": []}
    if not published.is_dir():
        for name in names:
            assert digest((vendor / name).read_bytes()) == recorded["files"][name], name
            found["files"][name] = label
            print(f"vendor/base/{name} matches the recorded digest of snapshot {label}", flush=True)
        return found
    snapshots = sorted((p for p in published.iterdir() if p.name.isdigit()), key=lambda p: int(p.name))
    newest = snapshots[-1].name
    found["newest"] = newest
    for name in names:
        data = (vendor / name).read_bytes()
        equal = [s.name for s in snapshots if (s / name).is_file() and (s / name).read_bytes() == data]
        assert equal, f"vendor/base/{name} equals no published snapshot: a private fork"
        found["files"][name] = equal[-1]
        if equal[-1] != newest:
            found["stale"].append(name)
            print(f"vendor/base/{name} matches snapshot {equal[-1]}; STALE: snapshot {newest} differs, re-vendor",
                  flush=True)
        else:
            print(f"vendor/base/{name} matches snapshot {newest}, the newest", flush=True)
    return found


if __name__ == "__main__":
    check_base(Path(__file__).resolve().parents[1])
    sys.exit(0)
