"""Check the published base snapshot, including in a crate-only archive."""
from hashlib import sha256
from pathlib import Path

base = Path("vendor/base")
pin = (base / "SNAPSHOT").read_text().strip()
published = Path("../../base/snapshot")
# The archive carries the published hashes for its subset of this snapshot.
expected = {}
for row in Path("vendor/SHA256SUMS").read_text().splitlines():
    digest, name = row.split()
    if name.startswith("base/"):
        expected[Path("vendor") / name] = digest

files = sorted(base.rglob("*.lsrk"))
if not files or set(files) != set(expected):
    raise SystemExit("Vendored base files differ from the snapshot manifest")
for path in files:
    source = path.read_bytes()
    name = path.relative_to(base)
    if sha256(source).hexdigest() != expected[path]:
        raise SystemExit(f"{path} differs from base snapshot {pin}")
    if published.is_dir() and source != (published / pin / name).read_bytes():
        raise SystemExit(f"{path} differs from published base snapshot {pin}")
    print(f"{path} matches base snapshot {pin}")
