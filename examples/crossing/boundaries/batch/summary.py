"""Two-stage bootstrap over link orders and paired processes."""
import csv
import importlib.util
from pathlib import Path
from statistics import median
import sys

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("joint", HERE.parent/"joint/summary.py")
joint = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(joint)
CASES = {
    "pool": (16, "fast/body private/body local/body fast/slow fast/repeat fast/lone fast/external "
                 "fast/ship fast/layout fast/neon fast/delay fast/dual wide/fast wide/delay wide/dual each/fast fill/fast"),
    "vectors": (9, "fast/layout fast/slow fast/external fast/ship fast/neon fast/delay fast/dual wide/fast wide/delay wide/dual"),
    "fresh": (9, "fast/delay fast/external fast/neon fast/dual fast/ship fast/layout fast/control wide/fast wide/delay wide/dual"),
    "emit": (4, "fast/ship fast/control fast/layout"),
}


def summarize(file):
    cells = {}
    with file.open() as f:
        for row in csv.DictReader(f):
            groups = cells.setdefault((row["app"], row["case"]), {})
            link = groups.setdefault(int(row["link"]), {})
            process = link.setdefault(int(row["trial"]), {})
            assert row["arm"] not in process and float(row["ns"]) > 0
            process[row["arm"]] = float(row["ns"])
    assert len(cells) == 8
    for (app, case), groups in sorted(cells.items()):
        print(app, case)
        count, ratios = CASES[case]
        assert set(groups) == set(range(4))
        arms = set(groups[0][0])
        assert len(arms) == count
        for link in groups.values():
            assert set(link) == set(range(36))
            assert all(set(process) == arms for process in link.values())
        print("ns", {k: round(median(median(p[k] for p in link.values())
                                    for link in groups.values()), 2) for k in sorted(arms)})
        for ratio in ratios.split():
            joint.compare(groups, ratio)


if __name__ == "__main__":
    summarize(Path(sys.argv[1]) if sys.argv[1:] else HERE/"samples.csv")
