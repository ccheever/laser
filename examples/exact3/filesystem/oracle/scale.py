"""Audit workload. Compare answers and print elapsed times without a speed gate."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

s = Path(os.environ["TMPDIR"])
count = 0


def compare(size, **args):
    global count
    wire = json.dumps(dict(root=str(root), **args)).encode() + b"\n"
    outputs = []
    times = []
    for path in ["rust-filesystem", "filesystem"]:
        start = time.monotonic()
        result = subprocess.run([s/path], input=wire, capture_output=True, timeout=300)
        times.append(round(time.monotonic()-start, 4))
        assert not result.returncode and not result.stderr, result.stderr[:200]
        outputs.append(result.stdout)
    assert outputs[0] == outputs[1] and "value" in json.loads(outputs[0]), (size, args)
    if size > 2**32:
        assert json.loads(outputs[0])["value"]["data"]["bytes"] == size
    count += 1
    print(args["op"], size, "Rust and K seconds", *times, flush=True)


with tempfile.TemporaryDirectory(dir=s) as d:
    root = Path(d)
    prior = 0
    for n in (500, 1000, 2000, 4000):
        for i in range(prior+1, n+1):
            (root/f"f{i:06d}").touch()
        compare(n, op="names")
        compare(n, op="inventory")
        prior = n
    compare(prior, op="tree")
    child = root / "f000000"
    child.mkdir()
    for name in ("a", "ab", "index.css", ".DS_Store", ".DS_Storf", "é", "a\tb"):
        (child/name).write_bytes(name.encode())
    compare(7, op="list", path=child.name)
    compare(prior+7, op="names", xx="list", aaaa="decoy")
    compare(prior+7, op="tree", limit=1, limiT=0)
with tempfile.TemporaryDirectory(dir=s) as d:
    root = Path(d)
    data = root/"data"
    for size in (65535, 65536, 65537, 16*1024*1024):
        with data.open("wb") as file:
            file.write(bytes(range(256)) * (size//256) + bytes(range(size%256)))
        compare(size, op="get", path="data", aaaa="decoy")
        compare(size, op="inventory")
    # A sparse file crosses u32 without consuming 4 GiB of disk.
    with data.open("wb") as file:
        file.seek(2**32)
        file.write(b"X")
    compare(data.stat().st_size, op="inventory")
print(count, "scale comparisons matched")
