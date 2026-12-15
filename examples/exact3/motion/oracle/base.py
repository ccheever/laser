"""Compare the entire vendored subset with numbered, published base snapshots."""
import hashlib
from pathlib import Path
import re


def verify_base():
    base=Path("vendor/base")
    index=base/"INDEX.md"
    hashes=dict(re.findall(r"^([0-9a-f]{64})  (.+)$",index.read_text(),re.M))
    paths={p.relative_to(base).as_posix() for p in base.rglob("*") if p.is_file() and p!=index}
    assert paths and paths==set(hashes.values()),"base inventory differs from vendor/base/INDEX.md"
    published=Path("../base/snapshot")
    versions=sorted((p for p in published.iterdir() if p.is_dir() and p.name.isdecimal()),
                    key=lambda p:int(p.name))
    assert versions,"missing published base snapshots"
    latest=versions[-1].name
    matches={}
    for digest,name in sorted(hashes.items(),key=lambda item:item[1]):
        data=(base/name).read_bytes()
        same=[v.name for v in versions if (v/name).is_file() and (v/name).read_bytes()==data]
        print("vendor/base/"+name,"matches",",".join(same) or "none",flush=True)
        assert same and latest in same,(name,"expected snapshot "+latest,same)
        assert hashlib.sha256(data).hexdigest()==digest,name
        matches[name]=same
    return latest,matches
