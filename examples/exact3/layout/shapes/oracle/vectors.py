"""Encode the independent oracle's JSON lines as K byte literals."""
import json
import os
from pathlib import Path
import struct
import subprocess

d = Path(os.environ["TMPDIR"])
library = (d / "library.lsrk").read_text() + Path("oracle/vectors.lsrk").read_text()
rows = (d / "cases.jsonl").read_text().splitlines()


def encode(line):
    w, t, b, shapes, points, data, edges, gaps = json.loads(line)
    words = [w, t, b, len(shapes), len(points), len(data), *edges, len(gaps), *shapes, *points]
    return struct.pack(f"<{len(words)}i", *words) + bytes(data) + b"".join(
        struct.pack("<ii", *pair) for pair in gaps
    )


def emit(start, end, size):
    with (d / "vectors.lsrk").open("w") as f:
        print(library, file=f)
        for i in range(start, end, size):
            part = rows[i:min(i+size, end)]
            raw = b"".join(map(encode, part))
            literal = "".join(f"\\x{b:02x}" for b in raw)
            print(f"@export_abi\nfn test_sh_batch_{i}() -> bool:\n\tfacets no_gc, fuel", file=f)
            print(f'\treturn sh_replay(input: b"{literal}",count: {len(part)})', file=f)


assert len(rows) == 44469
results = []
for start in range(0, len(rows), 4096):
    end = min(start + 4096, len(rows))
    emit(start, end, 128)
    cmd = [os.environ["LASER"], "test", d / "vectors.lsrk", "--target=native64", "--json"]
    run = subprocess.run(cmd, text=True, stdout=subprocess.PIPE)
    print(start, end, run.stdout.strip(), flush=True)
    run.check_returncode()
    result = json.loads(run.stdout)
    assert result["passed"] == (end - start + 127) // 128 and result["failed"] == 0
    assert result["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
    results.append({"first": start, "count": end - start, "tests": result["passed"]})
(d / "vectors.json").write_text(json.dumps(results))
