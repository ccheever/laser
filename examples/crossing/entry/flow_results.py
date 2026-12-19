"""Summarize LLP 0049.017.013.002 paired times, or collect from two completed runs."""
import csv
from pathlib import Path
from statistics import median
import subprocess
import sys

times = Path(__file__).with_name("flow") / "times.csv"


def collect(primary, alternate):
    print("caller,order,size,round,k,abi,inline,again,native,tuned")
    for order in ("0", "1", "2", "alt"):
        folder, index = (alternate, "0") if order == "alt" else (primary, order)
        for name in ("balance", "recover"):
            image = folder / (name + "-" + index) / "client"
            data = subprocess.check_output([image, "--time"], text=True).splitlines()
            if len(data) != 85 or data[0] != "size,round,k,abi,inline,again,native,tuned":
                raise ValueError("incomplete trial")
            for row in data[1:]:
                print(name, order, row, sep=",")


def report():
    with times.open() as file:
        rows = list(csv.DictReader(file))
    for name in ("balance", "recover"):
        for size in ("0", "257", "4096", "16777216"):
            for order in ("0", "1", "2", "alt"):
                group = [r for r in rows if (r["caller"], r["size"], r["order"]) ==
                         (name, size, order)]
                if sorted(int(r["round"]) for r in group) != list(range(1, 22)):
                    raise ValueError("rounds")
                print(name, size, order, int(median(int(r["k"]) for r in group)), end="")
                for col in ("abi", "inline", "native", "tuned", "again"):
                    v = sorted(int(r["k"])/int(r[col]) for r in group)
                    print(f" {col} {v[10]:.3f} [{v[5]:.3f},{v[15]:.3f}]", end="")
                print()


if __name__ == "__main__":
    if len(sys.argv) == 1:
        report()
    else:
        primary, alternate = map(Path, sys.argv[1:])
        collect(primary, alternate)
