"""Check the published contents, including the library-only build."""
from pathlib import Path

root = Path(__file__).resolve().parents[1]
snapshots = root.parent / "base" / "snapshot"
version = (root / "vendor/base/snapshot").read_text().strip()
for group in ("base", "libm"):
    assert (root / "vendor" / group / "snapshot").read_text().strip() == version
    files = sorted((root / "vendor" / group).glob("*.lsrk"))
    assert files
    for file in files:
        target = snapshots / version
        if group == "libm":
            target /= "libm"
        if file.read_bytes() != (target / file.name).read_bytes():
            raise SystemExit(f"{file} differs from base snapshot {version}")
        print(f"{group}/{file.name} matches base snapshot {version}")
