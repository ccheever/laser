import csv
import sys
import seams
import statistics
from gate import verify
import lzma
from workspace import FLEX, HERE, OUT, RUST, run, rust_flags

verify()
(OUT / "stock.rs").write_text((FLEX / "src/distribution.rs").read_text().replace("//!", "//", 1))
(OUT / "axes.bin").write_bytes(lzma.decompress((HERE / "oracle/axes.xz").read_bytes()))
run("clang", "-O3", "-std=c11", "-ffp-contract=off", "-c", "flex.c", "-o", "bench.o")
seams.check("targets")
table = OUT / "borrow-targets"
run("clang", "-O3", "-std=c11", "-ffp-contract=off", "-c", table/"targets.c", "-o", "targets.o")
run("rustc", *rust_flags(), f"-Clink-arg={OUT / 'bench.o'}", f"-Clink-arg={OUT / 'targets.o'}", HERE / "oracle/bench.rs",
    "-o", OUT / "bench", cwd=RUST)
raw = run(OUT / "bench").stdout.splitlines()
print(*[s for s in raw if "credits." in s or "Target bytes" in s])
data = "\n".join(s for s in raw if "credits." not in s and "Target bytes" not in s) + "\n"
print(data)
(OUT / "samples.csv").write_text(data)
rows = list(csv.DictReader(data.splitlines()))
for name in sorted({r["workload"] for r in rows}):
    samples = [r for r in rows if r["workload"] == name]
    assert len(samples) == 20
    print(name, "median ns", {k: statistics.median(int(r[k]) for r in samples)
          for k in samples[0] if k.endswith("_ns")})
    for a, b in [("control","rust"), ("k","rust"), ("k","matched")]:
        changes = sorted(100*(int(r[a+"_ns"])/int(r[b+"_ns"])-1) for r in samples)
        print(a, "vs", b, "percent", *(round(x, 2) for x in
              [changes[5], statistics.median(changes), changes[14]]))

if sys.argv[1:] == ['sections']:
    sys.exit(0)

from edge_bench import compare
compare()

from geo_bench import measure
measure()
