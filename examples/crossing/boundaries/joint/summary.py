"""Paired ns ratios, grouped first by link and then by process."""
import csv
from pathlib import Path
import random
from statistics import median
import sys

TX = """all/root all/repeat all/round all/partial all/rust all/fused
        all/plain all/shift root/repeat all/unfused combined/all combined/fused""".split()
APPS = """all/root all/round all/partial all/provider_all all/shipping
          root/repeat all/shift value/all value/provider_value
          provider_value/provider_all solo/root provider_solo/provider
          value/rust_pair provider_all/rust_pointer value/shipping value/set_neon
          value/root pin/value baseptr/value direct/value direct/pin direct/baseptr
          direct/root packed/shipping direct/hand direct/extern_pair direct/shipping direct/set_neon
          value/extern_pair provider_all/extern_pointer extern_pair/extern_pointer
          value/separate value/solo fill/shipping packed/rust_neon""".split()


def compare(groups, ratio):
    a, b = ratio.split("/")
    pairs = [[p[a]/p[b] for p in link.values()] for link in groups.values()]
    observed = list(map(median, pairs))
    rng = random.Random(211)
    dist = sorted(median(median(rng.choices(link, k=len(link)))
                         for link in rng.choices(pairs, k=len(pairs))) for _ in range(4000))
    print(f"{ratio:30} {median(observed):.3f} [{dist[99]:.3f}, {dist[3899]:.3f}]",
          f"links {min(observed):.3f}–{max(observed):.3f}")


def summarize(path, keys, ratios, count, arms, cases=None):
    cells = {}
    with path.open() as f:
        for row in csv.DictReader(f):
            lab = tuple(row[k] for k in keys)
            trials = cells.setdefault(lab, {}).setdefault(int(row["link"]), {})
            sample = trials.setdefault(int(row["trial"]), {})
            assert row["arm"] not in sample and float(row["ns"]) > 0
            sample[row["arm"]] = float(row["ns"])
    assert len(cells) == (cases if cases is not None else 5 if arms == 12 else 2)
    for label, groups in cells.items():
        assert set(groups) == set(range(4))
        assert all(set(link) == set(range(count)) for link in groups.values())
        keys = set(groups[0][0])
        assert len(keys) == arms and all(set(p) == keys for link in groups.values() for p in link.values())
        print(*label, "ns", {k: round(median(median(p[k] for p in link.values())
                                              for link in groups.values()), 2) for k in sorted(keys)})
        for ratio in ratios:
            compare(groups, ratio)


if __name__ == "__main__":
    base = Path(sys.argv[1]) if sys.argv[1:] else Path(__file__).resolve().parent
    summarize(base/"times.csv", ("case", "n"), TX, 48, 12)
    summarize(base/"apps.csv", ("app", "sets"), APPS, 56, 28)
