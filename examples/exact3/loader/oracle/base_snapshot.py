"""Check the exact shared sources, including when only this crate is exported."""
from pathlib import Path
import hashlib

# SHA-256 from examples/exact3/base/snapshot/006 for standalone archives.
published = {
    "digest.lsrk": "686bfe412fec42ca0b68242ac6e19506d4f87f3c2df9b020ab2e8d630670c3aa",
    "text.lsrk": "dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866",
}

def verify():
    folders = sorted(Path("../base/snapshot").glob("[0-9][0-9][0-9]"))
    found = {}
    for file in sorted(Path("vendor").rglob("base/**/*.lsrk")):
        name = file.relative_to(next(p for p in file.parents if p.name == "base")).as_posix()
        data = file.read_bytes()
        digest = hashlib.sha256(data).hexdigest()
        if folders:
            matches = [p.name for p in folders if (p/name).is_file() and (p/name).read_bytes() == data]
        else:
            matches = ["006"] if published.get(name) == digest else []
        if not matches:
            raise ValueError(f"{file} differs from every published base snapshot")
        print(file, "matches base", *matches)
        if "006" not in matches or published.get(name) != digest:
            raise ValueError(f"{file} differs from the adopted snapshot 006")
        found[str(file)] = dict(snapshot="006", sha256=digest)
    if set(found) != {"vendor/base/"+name for name in published}:
        raise ValueError(f"Unexpected base files {list(found)}")
    return found

if __name__ == "__main__":
    verify()
