"""Match every vendored base file against the latest published snapshot."""
from pathlib import Path
from hashlib import sha256

# Preserve the standalone crate build when exported without sibling directories.
published = {"006/text.lsrk": "dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866"}

def check():
    vendor = Path("vendor/base")
    snapshots = Path("../base/snapshot")
    files = {str(p.relative_to(vendor)):p for p in vendor.rglob("*") if p.is_file()}
    if files.keys() != published.keys():
        raise ValueError(f"unreviewed or missing base files: {files.keys() ^ published.keys()}")
    for name, p in files.items():
        version, relative = name.split("/",1)
        data = p.read_bytes()
        if sha256(data).hexdigest() != published[name]:
            raise ValueError(f"{p} differs from published snapshot {version}")
        if snapshots.exists():
            versions = sorted(q for q in snapshots.iterdir() if q.is_dir() and q.name.isdigit())
            matches = [q.name for q in versions if (q/relative).is_file() and (q/relative).read_bytes() == data]
            if not matches or matches[-1] != versions[-1].name:
                raise ValueError(f"{p} matches {matches}, expected latest {versions[-1].name}")
            print(p, "matches base snapshot", matches[-1])
        else:
            print(p, "matches published digest for base snapshot", version)
    return published

if __name__ == "__main__":
    check()
