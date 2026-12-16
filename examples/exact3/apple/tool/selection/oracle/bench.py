"""The exact pure Rust function and the production adapter share one optimizer."""
import csv
import os
from pathlib import Path
import statistics
import subprocess


def run(folder):
    original = Path(os.environ["RUST_TREE"]) / "apple/tool/src/selection.rs"
    for name, file in [("reference", original), ("linked", Path("oracle/adapter/queries.rs"))]:
        source = file.read_text()
        start = source.index("pub fn image_roots(")
        end = source.index("\n}", start) + 2
        (folder / (name + ".in")).write_text(source[start:end] + "\n")
    (folder / "bench.rs").write_bytes(Path("oracle/bench.rs").read_bytes())
    subprocess.run(["rustc", "--edition=2021", "-O", "bench.rs", "-L", "native=.",
                    "-l", "static=selection", "-o", "bench"], cwd=folder, check=True)
    data = subprocess.check_output([folder / "bench"], cwd=folder, text=True)
    print(data, end="")
    rows = list(csv.DictReader(data.splitlines()))
    if len(rows) != 21:
        raise RuntimeError("incomplete sample")
    for col in ("rust_ns", "k_ns", "control_ns"):
        print(col, statistics.median(int(row[col]) for row in rows))
    for col in ("k_ns", "control_ns"):
        changes = [100 * (int(row[col]) / int(row["rust_ns"]) - 1) for row in rows]
        print(col, "paired change (%) Q1, median, Q3", statistics.quantiles(changes))
    (folder / "pairs.csv").write_text(data)
