"""Drive the same stdin host used for the pinned build, without a Rust tree."""
from pathlib import Path
import subprocess, sys, tempfile

src = Path(sys.argv[1])
emit = Path("emit").resolve()
table = (src / "actor_v2.toml").read_bytes()
with tempfile.TemporaryDirectory(dir=".") as tmp:
    for n in (16383, 16384, 16385, len(table) + 20004):
        data = table + b"\n# " + b"x" * (n - len(table) - 4) + b"\n"
        subprocess.run([emit], cwd=tmp, input=data, check=True)
        for name in ("schema.lsrk", "wire.mjs"):
            assert (Path(tmp) / name).read_bytes() == (src / name).read_bytes(), (n, name)
        print("host matched", len(data), "input bytes")

# The full check compares the actual build script too. The array case
# exceeds both the sample's event budget and the old output capacity.
if len(sys.argv) == 3:
    import os
    reference = Path(sys.argv[2]).resolve()
    large = table + b'\n[message.Many]\nid=11\nfields=[' + b','.join(
        f'"f{i}:u64"'.encode() for i in range(3000)) + b']\n'
    with tempfile.TemporaryDirectory(dir=".") as tmp:
        base = Path(tmp).resolve()
        (base / "tables").mkdir()
        rust = base / "rust"
        rust.mkdir()
        for data in (table + b"\n# " + b"x" * 20000 + b"\n", large):
            (base / "tables/actor_v2.toml").write_bytes(data)
            subprocess.run([reference], cwd=base, env=dict(os.environ, OUT_DIR=str(rust)), check=True)
            subprocess.run([emit], cwd=base, input=data, check=True)
            expected = (rust / "wire.mjs").read_bytes()
            assert (base / "wire.mjs").read_bytes() == expected
            if data == large:
                assert len(expected) > 65536
            print(f"host matched Rust for {len(data)} input bytes and {len(expected)} page bytes")
