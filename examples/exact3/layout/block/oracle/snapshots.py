"""Match every shared base input, including license files, before building."""
from pathlib import Path
import hashlib,os
from run import base_snapshot

def audit():
    root=Path(os.environ.get("EXACT3_SNAPSHOTS","../../base/snapshot")).resolve()
    tags=sorted(p.name for p in root.iterdir() if p.is_dir() and p.name.isdecimal())
    assert tags and tags[-1]==base_snapshot,(tags,base_snapshot)
    found={}
    for path in sorted(Path("vendor/base").rglob("*")):
        if not path.is_file() or path==Path("vendor/base/SNAPSHOT"):continue
        rel=Path(*path.parts[3:])
        data=path.read_bytes()
        matches=[t for t in tags if (root/t/rel).is_file() and (root/t/rel).read_bytes()==data]
        print(path,"matches snapshots",",".join(matches) or "none",flush=True)
        assert matches and path.parts[2]==matches[-1]==tags[-1],(path,matches)
        found[str(path)]=dict(matches=matches,sha256=hashlib.sha256(data).hexdigest())
    assert found
    return found
