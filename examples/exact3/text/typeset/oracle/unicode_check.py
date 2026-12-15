"""Keep the pinned table authoritative when the local Rust has other Unicode data."""
import hashlib
import os
from pathlib import Path
import re

d = Path(os.environ["d"])
host = (d / "rustc.log").read_text().split()[1]
pin = re.search(r'^channel\s*=\s*"([^"]+)"', (Path(os.environ["RUST_TREE"]) / "rust-toolchain.toml").read_text(), re.M)[1]
data = Path("printable.lsrk").read_bytes()
assert pin == "1.100.1", "regenerate printable.lsrk and Unicode diagnostics for the new pin"
assert hashlib.sha256(data).hexdigest() == "cb028432664a4f41520ece327e9a9109b078d5ecf8d7f180a84180c5163e3a0a"
same = data == (d / "printable.lsrk").read_bytes()
print(f"K escape data from rustc {pin}, comparison built by rustc {host}")
if host == pin:
    assert same, "pinned Unicode extraction differs"
print("full table matches" if same else "host Unicode table differs, pinned comparison NOT RUN")
