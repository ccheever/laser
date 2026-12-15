"""Check vendored inputs even in a standalone scratch copy of the crate."""
import hashlib, json
from pathlib import Path

def check_base(src):
    vendor=src/"vendor/base"
    version=(vendor/"SNAPSHOT").read_text().strip()
    assert version=="006",version
    files=json.loads((src/"oracle/base-006.json").read_text())
    assert sorted(files)==sorted(p.name for p in vendor.glob("*.lsrk"))
    published=src.parents[1]/"base/snapshot"
    if published.exists():
        assert max(p.name for p in published.iterdir() if p.name.isdigit())==version
    for name,digest in files.items():
        data=(vendor/name).read_bytes()
        assert hashlib.sha256(data).hexdigest()==digest,name
        if published.exists():
            assert data==(published/version/name).read_bytes(),name
        print("vendor/base/"+name+" matches snapshot "+version,flush=True)
    return files

if __name__=="__main__":
    check_base(Path(__file__).resolve().parents[1])
