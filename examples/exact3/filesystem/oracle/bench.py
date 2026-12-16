import base64
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

s = Path(os.environ["TMPDIR"])
with tempfile.TemporaryDirectory(dir=s) as d:
    root = Path(d)
    payload = bytes(range(256))*16
    (root / "note").write_bytes(payload)
    request = json.dumps(dict(op="get", path="note", root=d)).encode()+b"\n"
    expected = b'{"value":"' + base64.b64encode(payload) + b'"}\n'
    rows = ["pair,first,rust_ns,k_ns,rust_peak_kib,k_peak_kib"]
    for i in range(3):
        names = ["rust-filesystem", "filesystem"]
        if i % 2:
            names.reverse()
        pair = {}
        for name in names:
            start = time.monotonic_ns()
            darwin = sys.platform == "darwin"
            options = ["-l"] if darwin else ["-f", "%M", "-o", root/"rss"]
            run = subprocess.run(["/usr/bin/time", *options, s/name, "--serve-reads"],
                                 input=request*256, capture_output=True, check=True)
            elapsed = time.monotonic_ns()-start
            assert run.stdout == expected*256
            if darwin:
                rss = int(re.search(rb"(\d+)\s+maximum resident set size", run.stderr)[1]) // 1024
            else:
                rss = int((root/"rss").read_text())
            pair[name] = elapsed, rss
        r, k = pair["rust-filesystem"], pair["filesystem"]
        rows.append(f"{i+1},{names[0]},{r[0]},{k[0]},{r[1]},{k[1]}")
    print("\n".join(rows))
    (s/"bench.csv").write_text("\n".join(rows)+"\n")
