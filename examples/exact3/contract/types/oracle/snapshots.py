"""Verify nested base copies even when the crate is built out of tree."""
from hashlib import sha256
from pathlib import Path

# SHA-256 of each file in examples/exact3/base/snapshot/007 used here.
PIN = "007"
FILES = {
    "libm/integral.lsrk": "7ccb5fd3de2311315ced634a72fb13065927b571d2387c868ba661c5d41a8caa",
    "radix.lsrk": "51ee41282c02c0a3dd071fbb325107000222a7f1e57ded1d041cedb8ce88e76a",
    "json.lsrk": "9e301fafa6b636eecddda9186b4b2f912d17d5177a0bd1bab36d8f616c13e4d2",
    "fields.lsrk": "05063c8d6ec91a38418759f5bcba48064cafaa9627c9fd4c8435560f88aba581",
    "number.lsrk": "19fd12c61a34c726c50edc41fd13807c99934d4a04789f03fcfea35446cfbbee",
    "text.lsrk": "dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866",
}


def verify(root):
    published = root.parent.parent / "base/snapshot"
    # An archive uses the pinned digests. A repository checkout has
    # the newest publication, even when its version has advanced.
    versions = sorted(p for p in published.glob("[0-9][0-9][0-9]") if p.is_dir())
    latest = versions[-1] if versions else None
    found = {}
    for path in sorted(root.glob("**/vendor/base/**/*.lsrk")):
        data = path.read_bytes()
        name = str(path.relative_to(root))
        key = 'libm/'+path.name if path.parent.name=='libm' else path.name
        if latest is not None:
            if key not in FILES or data != (latest / key).read_bytes():
                raise ValueError(f"{name} disagrees with published snapshot {latest.name}")
            version = latest.name
        else:
            if sha256(data).hexdigest() != FILES.get(key):
                raise ValueError(f"{name} does not match archived snapshot {PIN}")
            version = PIN
        print("Base", name, version)
        found[name] = version
    for name in FILES:
        if f"vendor/base/{name}" not in found:
            raise FileNotFoundError(name)
    return found


if __name__ == "__main__":
    verify(Path.cwd())
