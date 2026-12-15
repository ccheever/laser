"""Verify nested base copies even when the crate is built out of tree."""
from hashlib import sha256
from pathlib import Path

# SHA-256 of each file in examples/exact3/base/snapshot/006 used here.
PIN = "006"
FILES = {
    "fields.lsrk": "05063c8d6ec91a38418759f5bcba48064cafaa9627c9fd4c8435560f88aba581",
    "number.lsrk": "19fd12c61a34c726c50edc41fd13807c99934d4a04789f03fcfea35446cfbbee",
    "text.lsrk": "dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866",
}


def verify(root):
    published = root.parent.parent / "base/snapshot"
    found = {}
    for path in sorted(root.glob("**/vendor/base/**/*.lsrk")):
        data = path.read_bytes()
        name = str(path.relative_to(root))
        if sha256(data).hexdigest() != FILES.get(path.name):
            raise ValueError(f"{name} does not match snapshot {PIN}")
        if published.exists() and data != (published / PIN / path.name).read_bytes():
            raise ValueError(f"{name} disagrees with published snapshot {PIN}")
        print("Base", name, PIN)
        found[name] = PIN
    for name in FILES:
        if f"vendor/base/{name}" not in found:
            raise FileNotFoundError(name)
    return found


if __name__ == "__main__":
    verify(Path.cwd())
