"""Raw paired process measurements for the band-index sweep."""
import csv
import os
import json
from pathlib import Path
import re
import statistics
import subprocess
import sys

tmp = Path(os.environ["TMPDIR"])
exe = tmp / "bench"
checksum = set()


def sample(mode):
    # GNU time reports KiB. Darwin time reports bytes.
    opts = ["-f", "%M maximum resident set size"] if sys.platform=="linux" else ["-l"]
    p = subprocess.run(["/usr/bin/time", *opts, exe, mode], text=True, capture_output=True, check=True)
    elapsed, answer = map(int, p.stdout.split())
    checksum.add(answer)
    assert len(checksum)==1 and answer!=0
    rss = int(re.search(r"(\d+)\s+maximum resident set size", p.stderr)[1])
    return elapsed, rss*1024 if sys.platform=="linux" else rss, answer


def bench(run, owner, deps):
    run("rustc", "--edition=2021", "-O", "-C", "lto=thin", "-C", "codegen-units=1",
        "-C", "panic=abort", "--extern", "lb_native="+str(owner/"liblb_native.rlib"),
        "--extern", "exact_layout="+str(deps/"libexact_layout.rlib"),
        *["-Ldependency="+p for p in json.loads((tmp/"deps.json").read_text())], "oracle/bench.rs", "-o", exe)
    print("band-index sweep, 64 x 11 sessions")
    sample("rust")
    sample("k")
    groups = {"rust": [], "k": []}
    pairs = []
    with Path("oracle/baseline.csv").open("w") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["pair","mode","ns","rss_bytes","checksum"])
        for i in range(12):
            order = ["rust", "k"] if i<9 else ["rust","rust"]
            if i%2:
                order.reverse()
            times = []
            for mode in order:
                row = sample(mode)
                print(i, mode, *row)
                w.writerow([i, mode, *row])
                times.append(row[0])
                if i<9:
                    groups[mode].append(row)
            if i<9:
                pairs.append(groups['k'][-1][0] / groups['rust'][-1][0]-1)
    for mode, rows in groups.items():
        print(mode, "median ns and RSS", *(statistics.median(col) for col in list(zip(*rows))[:2]))
    print("paired changes", min(pairs), statistics.median(pairs), max(pairs))
