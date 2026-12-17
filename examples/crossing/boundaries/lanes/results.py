"""Same paired two-stage resampling as the extraction trial."""
import csv
from pathlib import Path
from statistics import median
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"joint"))
from summary import compare


def report(path):
    cells = {}
    with path.open() as f:
        for row in csv.DictReader(f):
            groups = cells.setdefault((row["app"], row["case"]), {})
            link = groups.setdefault(int(row["link"]), {})
            process = link.setdefault(int(row["trial"]), {})
            assert row["arm"] not in process and float(row["ns"]) > 0
            process[row["arm"]] = float(row["ns"])
    tails = any(case == "odd" for _, case in cells)
    cases = ("all", "short", "long", "odd", "even") if tails else ("pool", "vectors", "fresh")
    assert set(cells) == {(app, case) for app in ("mini-react-runtime", "sloppy-react-dashboard")
                          for case in cases}
    for (app, case), groups in sorted(cells.items()):
        print(app, case)
        assert set(groups) == set(range(4))
        arms = set(groups[0][0])
        if tails:
            assert arms == {"paired", "ahead", "folded", "first", "last", "split"}
            trials = 24
            ratios = "ahead/paired folded/paired ahead/first folded/last ahead/split folded/split".split()
        else:
            initial = "paired" not in arms
            assert len(arms) == (12 if initial else 16)
            trials = 36 if initial else 32
            ratios = [arm+"/"+name for arm in (["carry"] if initial else ["carry", "paired"])
                      for name in sorted(arms-{arm})]
        if "by_record" in arms:
            assert {"by_batch", "paired", "pair30", "ship", "four", "split", "widen"} <= arms
            controls = ("paired", "pair30", "ship", "four", "split", "widen",
                        "control" if case == "fresh" else "safe")
            ratios = [arm+"/"+name for arm in ("by_batch", "by_record")
                      for name in controls]
        for link in groups.values():
            assert set(link) == set(range(trials))
            assert all(set(process) == arms for process in link.values())
        print("ns", {k: round(median(median(p[k] for p in link.values())
                                    for link in groups.values()), 2) for k in sorted(arms)})
        for ratio in ratios:
            compare(groups, ratio)


if __name__ == "__main__":
    report(Path(sys.argv[1]) if sys.argv[1:] else HERE/"samples.csv")
