import csv
import statistics
import shutil
import sys
from check import work, tree, run

def bench():
    run([sys.executable, "-B", "oracle/workspace.py"])
    shutil.copyfile("oracle/bench.rs", tree / "apple/tool/examples/at_bench.rs")
    command = ["cargo", "rustc", "--offline", "--locked", "-p", "exact-apple-tool",
               "--example", "at_bench", "--", "-C", "opt-level=3", "-C", "debug-assertions=no",
               "-C", "overflow-checks=no", "-L", f"native={work}", "-l", "static=at"]
    run(command, cwd=tree, log="bench-build.log")
    binary = work / "cargo" / "debug/examples/at_bench"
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
