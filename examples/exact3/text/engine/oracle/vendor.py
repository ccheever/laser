"""Refuse a private fork or an outdated base dependency before assembly."""
from pathlib import Path

def check():
    here = Path(__file__).resolve().parents[1]
    snapshots = here.parents[1]/"base/snapshot"
    versions = sorted(d for d in snapshots.iterdir() if d.name.isdecimal())
    newest = versions[-1]
    result = {}
    for path in sorted((here/"vendor/base").rglob("*")):
        if not path.is_file():
            continue
        relative = path.relative_to(here/"vendor/base"/newest.name)
        data = path.read_bytes()
        matches = [v.name for v in versions if (v/relative).is_file() and (v/relative).read_bytes()==data]
        print("base", relative, matches, flush=True)
        assert newest.name in matches, (relative,matches,newest)
        result[str(relative)] = matches
    assert result
    return result
