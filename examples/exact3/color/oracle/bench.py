"""Run three pairs once. The host timer samples whole-process peak RSS."""
from pathlib import Path
import os
import re
import subprocess

d = Path(os.environ["LANE_ROOT"]) / "scratch"
for arm, target in [("rust", Path(os.environ["CARGO_TARGET_DIR"])), ("k", d/"adapter-target")]:
    lib = target/"release"
    cmd = ["rustc", "--edition=2021", "-Copt-level=3", "-Clto=thin", "-Ccodegen-units=1",
           "-Cpanic=abort", "oracle/bench.rs", "--extern", f"exact_color={lib}/libexact_color.rlib",
           f"-Ldependency={lib}/deps", "-o", d/f"bench-{arm}"]
    if arm == "k":
        cmd.append(f"-Clink-arg={d}/native/color.o")
    subprocess.run(cmd, check=True)

print("css-oklab-pixel 10000 iterations")
print("pair arm elapsed_ns max_rss_bytes checksum")
checksums = set()
for pair in range(1,4):
    for arm in (["rust", "k"] if pair % 2 else ["k", "rust"]):
        p = subprocess.run(["/usr/bin/time", "-l", d/f"bench-{arm}"],
                           text=True, capture_output=True, check=True)
        ns, checksum = p.stdout.split()
        checksums.add(checksum)
        rss = re.search(r"(\d+)\s+maximum resident set size", p.stderr)[1]
        print(pair, arm, ns, rss, checksum, flush=True)
        assert len(checksums) == 1
