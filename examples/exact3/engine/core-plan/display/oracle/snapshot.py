"""Check the published snapshot, or its recorded digests in an isolated archive."""
import hashlib
import json
from pathlib import Path

def verify():
    pin = json.loads(Path("oracle/base.json").read_text())
    root = Path("../../../base/snapshot")
    snapshots = sorted(p for p in root.glob("[0-9][0-9][0-9]") if p.is_dir())
    files = {f.name:f for f in Path("vendor/base").glob("*.lsrk")}
    if set(files) != set(pin["files"]):
        raise ValueError("Base inventory differs from oracle/base.json")
    for name,f in sorted(files.items()):
        data = f.read_bytes()
        matches = [p.name for p in snapshots if (p/name).is_file() and (p/name).read_bytes()==data]
        if snapshots:
            print(f"{f} matches snapshots {matches}",flush=True)
            if snapshots[-1].name not in matches:
                raise ValueError(f"{f} differs from newest published snapshot {snapshots[-1].name}")
        if hashlib.sha256(data).hexdigest()!=pin["files"][name]:
            raise ValueError(f"{f} differs from pinned snapshot digest")
        print(f"{f} verified snapshot {pin['snapshot']} digest",flush=True)
    return dict(**pin, source="published" if snapshots else "archive digests")
