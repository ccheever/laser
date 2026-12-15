"""Resolve shared base files once and reject edited vendor copies."""
from hashlib import sha256
import json
import os
from pathlib import Path

def releases(root):
    # The parent can run groups from an isolated copy of layout/api.
    # In that case it can pass BASE_SNAPSHOTS or use published digests.
    if not root.is_dir():
        return json.loads(Path(__file__).with_name("base.json").read_text())
    out={}
    for version in sorted(root.glob("[0-9][0-9][0-9]")):
        for path in version.rglob("*.lsrk"):
            name=path.relative_to(version).as_posix()
            digest=sha256(path.read_bytes()).hexdigest()
            out.setdefault(name,{})[digest]=version.name
    return out

def resolve(api, sources):
    root=Path(os.environ.get("BASE_SNAPSHOTS",api.parents[1]/"base/snapshot")).resolve()
    published=releases(root)
    latest=max(v for versions in published.values() for v in versions.values())
    matches={}
    for i,source in enumerate(sources):
        path=api/source
        if "vendor/base/" not in source:
            continue
        name=source.split("vendor/base/")[1]
        if name.split("/")[0].isdigit():
            name=name.split("/",1)[1]
        digest=sha256(path.read_bytes()).hexdigest()
        version=published[name].get(digest)
        if not version:
            raise ValueError(f"{source} differs from every published base snapshot")
        used=version
        if version!=latest and root.is_dir():
            replacement=root/latest/name
            if replacement.is_file():
                sources[i]=os.path.relpath(replacement,api)
                used=latest
        matches[source]=dict(matches=version,joined=used)
    return matches

if __name__=="__main__":
    root=Path(__file__).resolve().parents[4]/"base/snapshot"
    assert root.is_dir()
    keep=releases(root)
    print(json.dumps({k:v for k,v in keep.items() if k in ("text.lsrk","table.lsrk")
                      or k.startswith("libm/")},sort_keys=True,indent=2))
