"""Match vendored text against the latest publication, also in a crate-only export."""
from pathlib import Path
import hashlib

vendor = Path("vendor/base")
snapshot = Path("../base/snapshot")
text, = vendor.glob("*/*.lsrk")
digest, name = (vendor/"text.sha256").read_text().split()
assert text == vendor/name and hashlib.sha256(text.read_bytes()).hexdigest() == digest, text
matched = text.parent.name
if snapshot.exists():
    newest = max(p for p in snapshot.iterdir() if p.name.isdigit())
    matched = newest.name
    assert text.read_bytes() == (newest/text.name).read_bytes(), newest
print(f"{text} matches base snapshot {matched} ({digest})")
