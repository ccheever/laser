import csv
import statistics
import sys
from check import work, run, optimized

def bench():
    run([sys.executable, "-B", "oracle/workspace.py"])
    _, binary = optimized("bench")
    data = run([str(binary)])
    print(data, end='')
    rows = list(csv.DictReader(data.splitlines()))
    assert len(rows) == 21
    for name in ['rust_ns','k_ns','control_ns']:
        print(name, statistics.median(int(row[name]) for row in rows))
    for name in ['k_ns','control_ns']:
        change = [100 * (int(row[name]) / int(row['rust_ns']) - 1) for row in rows]
        print(name, 'paired change (%) Q1, median, Q3', statistics.quantiles(change, n=4))
    (work / "pairs.csv").write_text(data)

if __name__ == "__main__":
    bench()
