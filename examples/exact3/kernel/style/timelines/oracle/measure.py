"""Paired process samples over the shipping and timeline-overlay interfaces."""
import re
import shutil
from statistics import median
import sys


def bench(c, env):
    for key in ("stock", "integrated"):
        c.cargo(key, "build", "--jobs=1", "--example", "bench", "-p", "exact-kernel-style",
                env=env if key == "integrated" else None)

    def sample(key, workload):
        exe = c.target / key / "release/examples/bench"
        rss = c.work / "rss"
        timer = shutil.which("time")
        if sys.platform == "darwin":
            raw = c.run(timer, "-l", "-o", rss, exe, workload)
            peak = int(re.search(r"(\d+)\s+maximum resident set size", rss.read_text())[1])
        else:
            raw = c.run(timer, "-f", "%M", "-o", rss, exe, workload)
            peak = int(rss.read_text()) * 1024
        *answers, total = raw.splitlines()
        warmup, calls, ns, checksum = map(int, total.split())
        rounds = 2_000_000 if workload == "place" else 80_000
        assert answers and ns > 0 and peak > 0 and calls == len(answers) * rounds
        return dict(ns=ns, peak_rss_bytes=peak), dict(
            answers=answers, checksum=checksum, calls=calls, warmup=warmup)

    c.report["workloads"] = {}
    for workload in ("parse", "place"):
        _, expected = sample("stock", workload)
        assert sample("integrated", workload)[1] == expected
        samples = []
        for i in range(9):
            pair = {}
            order = ["stock", "integrated", "control"]
            order = order[i % 3:] + order[:i % 3]
            for name in order[::(-1 if i % 2 else 1)]:
                key = "stock" if name == "control" else name
                pair[name], answers = sample(key, workload)
                assert answers == expected
            samples.append(pair)
            print(workload, pair, flush=True)

        def change(name):
            pct = [100 * (p[name]["ns"] / p["stock"]["ns"] - 1) for p in samples]
            return dict(median=median(pct), minimum=min(pct), maximum=max(pct))

        c.report["workloads"][workload] = dict(
            samples=samples, paired_change_pct=change("integrated"),
            control_change_pct=change("control"), **expected)
