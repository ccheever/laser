"""Refuse modified or superseded copies of the shared base."""
from pathlib import Path


def check_base(root):
    snapshots = next(parent / "base/snapshot" for parent in root.parents
                     if (parent / "base/snapshot").is_dir())
    versions = sorted((p for p in snapshots.iterdir() if p.name.isdigit()),
                      key=lambda p: int(p.name), reverse=True)
    latest = versions[0]
    vendor = root / "vendor/base"
    expected = {root / f for f in (root / "order").read_text().splitlines()
                if f.startswith("vendor/base/")}
    actual = {f for f in vendor.rglob("*") if f.is_file()}
    if not expected or actual != expected:
        raise ValueError(f"{root.name} base file list differs from order")
    for f in sorted(actual):
        contents = f.read_bytes()
        match = next((p.name for p in versions if (p / f.name).is_file()
                      and (p / f.name).read_bytes() == contents), None)
        print(root.name, f.relative_to(root), "matches", match, flush=True)
        if match != latest.name or f.parent.name != latest.name:
            raise ValueError(f"{f.name} must match base {latest.name}")
    return latest.name
