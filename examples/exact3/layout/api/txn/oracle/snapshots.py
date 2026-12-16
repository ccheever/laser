"""Verify the base inputs, including the lead's detached API copies."""
import hashlib
import json
from pathlib import Path

def verify_inputs(api):
    snapshots=api.parents[1]/"base/snapshot"
    if snapshots.is_dir():
        from vendor import check
        result=check(api,snapshots)
        for name,matches in result["matches"].items():
            if result["latest"] not in matches:
                raise ValueError("Obsolete base input: "+name)
        return result
    # The lead also runs groups from a copy of layout/api alone. For
    # those copies use the committed digests of the published snapshots.
    catalog=json.loads(Path(__file__).with_name("base.json").read_text())
    matched={}
    for folder in sorted(api.glob("**/vendor/base")):
        for path in sorted(folder.rglob("*")):
            if not path.is_file() or path.name=="SNAPSHOT.md": continue
            name=path.relative_to(api).as_posix()
            relative=path.relative_to(folder)
            if relative.parts[0].isdigit(): relative=Path(*relative.parts[1:])
            digest=hashlib.sha256(path.read_bytes()).hexdigest()
            versions=catalog["files"][relative.as_posix()].get(digest,[])
            print(name,"matches base",", ".join(versions) or "NONE",flush=True)
            if catalog["latest"] not in versions:
                raise ValueError("Unpublished or obsolete base input: "+name)
            matched[name]=versions
    assert "vendor/base/table.lsrk" in matched
    return {"latest":catalog["latest"],"matches":matched}

if __name__=="__main__":
    root=Path(__file__).resolve().parents[4]/"base/snapshot"
    versions=sorted(p for p in root.iterdir() if p.is_dir() and p.name.isdigit())
    files={}
    for version in versions:
        for path in sorted(version.rglob("*")):
            if not path.is_file() or path.suffix not in (".lsrk",".txt"): continue
            key=path.relative_to(version).as_posix()
            digest=hashlib.sha256(path.read_bytes()).hexdigest()
            files.setdefault(key,{}).setdefault(digest,[]).append(version.name)
    print(json.dumps({"latest":versions[-1].name,"files":files},indent=2,sort_keys=True))
