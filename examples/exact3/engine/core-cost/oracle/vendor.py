"""Refuse local changes and stale snapshots before compiling the K join."""
import os
from pathlib import Path
base=Path(os.environ.get("BASE_SNAPSHOTS","../../base/snapshot"))
snapshots=sorted((p for p in base.iterdir() if p.is_dir() and p.name.isdigit()),key=lambda p:int(p.name))
new=snapshots[-1]
local=Path("vendor/base")
bad=[]
for path in sorted(local.glob("*.lsrk")):
    matches=[p.name for p in snapshots if (p/path.name).is_file()
             and path.read_bytes()==(p/path.name).read_bytes()]
    print(path, "matches", ",".join(matches) or "none")
    if new.name not in matches: bad.append(path.name)
if (local/"snapshot").read_text().strip()!=new.name: bad.append("snapshot")
if bad: raise SystemExit(f"base {new.name} required for {bad}")
