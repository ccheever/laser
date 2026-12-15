"""Refuse private edits to the shared K base."""
from pathlib import Path

versions=sorted(path for path in Path("../../base/snapshot").iterdir() if path.is_dir() and path.name.isdigit())
for path in sorted(Path("vendor/base").glob("*.lsrk")):
    matches=[v.name for v in versions if (v/path.name).is_file() and (v/path.name).read_bytes()==path.read_bytes()]
    if not matches:
        raise SystemExit(f"{path} differs from every published base snapshot")
    print(path,"matches base",", ".join(matches))
