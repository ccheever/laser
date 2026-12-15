"""Refuse stale base snapshots, even if an old file still passes the examples."""
import os
from pathlib import Path

root = Path(os.environ.get("CP_BASE_DIR", "../../../base")) / "snapshot"
latest = max(path for path in root.glob("[0-9][0-9][0-9]") if path.is_dir())
for path in sorted(Path("vendor/base").rglob("*")):
    if path.is_file():
        source = latest / path.relative_to(Path("vendor/base") / latest.name)
        if path.read_bytes() != source.read_bytes():
            raise SystemExit(f"stale base copy {path}, expected {source}")
        print("matched", path)
