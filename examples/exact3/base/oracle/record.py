"""Collect the raw samples and summaries from successful runner logs."""
import os
from pathlib import Path
import re
import statistics as st
import sys

scratch = Path(os.environ["LANE_ROOT"]) / "scratch"
for name in sys.argv[1:]:
    log = (scratch / ("log"+name)).read_text()
    vals = (scratch / name / "results").read_text()
    assert vals in log and 'Traceback' not in log
    rows = [s for s in vals.splitlines() if s.count(",")==4]
    Path(f"oracle/{name}.csv").write_text("work,batch,k_ns,rust_ns,rust_control_ns\n"+"\n".join(rows)+"\n")
    rss = re.search(r"(\d+)  maximum resident",log)[1]
    lean = re.search(r"(\d+/\d+) CheckIr",log)[1]
    wasm = re.search(r"LEAN (\d+/\d+)",log)[1]
    tests = re.search(r'"passed":(\d+)', log)[1]
    count = log.count("caught ")
    for work in sorted(set(r.split(',')[0] for r in rows)):
        samples = [list(map(int,r.split(',')[2:])) for r in rows if r.startswith(work+',')]
        assert len(samples)==9
        changes = [(a/b-1)*100 for a,b,c in samples]
        noise = [(c/b-1)*100 for a,b,c in samples]
        print(f"| [{work}](oracle/{name}.csv) | {tests} | {count} | {lean}, {wasm} | {rss} | {st.median(changes):+.1f}% [{min(changes):+.1f}, {max(changes):+.1f}] | {st.median(noise):+.1f}% |")
