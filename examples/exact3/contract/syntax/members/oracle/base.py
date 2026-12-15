"""Require the same published base as the production syntax join."""
from pathlib import Path

syntax = Path(__file__).resolve().parents[2]
snapshots = syntax.parents[1] / "base/snapshot"
latest = max(p for p in snapshots.iterdir() if p.is_dir() and p.name.isdecimal())
vendor = syntax / "vendor/base"
files = sorted(vendor.glob("*.lsrk"))
assert files and (vendor / "SNAPSHOT").read_text().strip() == latest.name
for path in files:
    if path.read_bytes() != (latest / path.name).read_bytes():
        raise SystemExit(f"{path.name} differs from base snapshot {latest.name}")
    print(path.name, "matches base snapshot", latest.name)
