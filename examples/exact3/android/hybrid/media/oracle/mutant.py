"""One mechanical mutation. Keep the fixed Rust answers and every applicable test."""
import runpy
import shutil
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path.cwd() / "oracle"))
import check as c
import combined

root = c.ROOT / "media"
oracle = root / "oracle"
combined.joined(c.WORK, ["media"])
release = (c.WORK / "hybrid.lsrk").read_text()
body = (oracle / "replay.lsrk").read_text()
lines = (oracle / "vectors.txt").read_text().splitlines()
focus = runpy.run_path(str(oracle / "setup.py"))["focus"]
release, body, lines = focus(sys.argv[1], release, body, lines, root)
shutil.copyfile(c.ROOT / "vendor/base/text.lsrk", c.WORK / "text.lsrk")
raw = bytearray()
for line in lines:
    tag, a, b = line.split()
    x, y = c.unhex(a), c.unhex(b)
    raw.extend(struct.pack("<3I", int(tag), len(x), len(y)) + x + y)
assert raw
driver = (c.ROOT / "oracle/group.lsrk").read_text().replace("GROUP", "media")
src = release + "\n" + c.literal("TRACES", raw) + body + "\n" + driver
assert src.count("pub fn test_ah_") == src.count("@export_abi\npub fn test_ah_")
(c.WORK / "cases.lsrk").write_text(src)
c.run([c.LASER, "build", "cases.lsrk", "--dev", "--lean", "--target=wasm32",
       "--wasm-ld-arg=-zstack-size=1048576", "-o", "cases.wasm"])
c.run(["node", str(c.ROOT / "oracle/group.js"), "media", "all"])
