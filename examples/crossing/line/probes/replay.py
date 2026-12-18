"""Paired authoring diagnostics. OLD and NEW checked with the same Lean binary."""
import csv
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from time import perf_counter_ns

HERE = Path(__file__).resolve().parent
paths = sorted(HERE.glob("*.lsrk")) + [HERE.parent / "elm/development/proofs/publish.lsrk"]
old, new = sys.argv[1:]
out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["probe", "pair", "first", "build", "ms", "bytes", "approved", "total"])
with tempfile.TemporaryDirectory() as folder:
    dump = Path(folder) / "call.lsrw"
    env = dict(os.environ, LASER_DUMP_LSRW=str(dump))
    for pair in range(9):
        for path in paths:
            for i in (pair % 2, 1 - pair % 2):
                start = perf_counter_ns()
                log = subprocess.check_output(
                    [(old, new)[i], "verify", path, "--lean", "--explain"],
                    env=env, stderr=subprocess.STDOUT, text=True)
                ms = (perf_counter_ns() - start) / 1e6
                mask = re.search(r"(\d+)/(\d+) sites Lean-certified", log)
                if not mask or "cutpoints_ok=false" in log:
                    raise ValueError(log)
                size = dump.stat().st_size
                dump.unlink()
                if pair:
                    out.writerow([path.stem, pair, int(i == pair % 2), ["old","new"][i],
                                  round(ms, 3), size, *mask.groups()])
