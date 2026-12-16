"""Compare bytes, independent of the historical directory of the local copy."""
import os
from pathlib import Path

root = Path(os.environ.get("CP_BASE_DIR", "../../../base")) / "snapshot"
snapshots = sorted(p for p in root.glob("[0-9][0-9][0-9]") if p.is_dir())
if not snapshots:
    raise SystemExit(f"no base snapshots in {root}")
vendor = Path("vendor/base")
for path in sorted(vendor.rglob("*")):
    if path.is_file():
        name = path.relative_to(vendor)
        if name.parts[0].isdigit():
            name = Path(*name.parts[1:])
        data = path.read_bytes()
        matches = [p.name for p in snapshots
                   if (p/name).is_file() and (p/name).read_bytes() == data]
        print(path, "matches base snapshots", ", ".join(matches) or "none")
        if snapshots[-1].name not in matches:
            raise SystemExit(f"stale base copy {path}, expected {snapshots[-1]/name}")
