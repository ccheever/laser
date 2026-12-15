"""Check provenance against the base snapshots published in this checkout."""
from pathlib import Path


def verify():
    base = Path("vendor/base")
    published = Path("../../base/snapshot")
    snapshots = sorted(p for p in published.iterdir() if p.name.isdecimal())
    results = {}
    for path in sorted(base.rglob("*.lsrk")):
        version, *parts = path.relative_to(base).parts
        data = path.read_bytes()
        matches = [p.name for p in snapshots if (p.joinpath(*parts).is_file()
                   and p.joinpath(*parts).read_bytes() == data)]
        print(path, "matches base snapshots", ", ".join(matches) or "none")
        if version not in matches or snapshots[-1].name not in matches:
            raise SystemExit(f"{path} must match both {version} and {snapshots[-1].name}")
        results[str(path)] = matches
    if not results:
        raise SystemExit("missing vendored base")
    return results
