import csv
import os
from run import API, OUT, ROOT, build, join, run, rust

src = OUT / "bench.lsrk"
src.write_text(join(["oracle/bench.lsrk"]))
lib = OUT / "libbench.a"
build(src, "native64", ["--emit-abi", OUT, "--static-lib", lib])
print("K library unresolved symbols", run("nm", "-u", lib, capture=True))
os.environ["LA_BINDING"] = str(OUT / "bench.rs")
run("rustc", *rust(), "-Clto=thin", f"-Lnative={OUT}", "-lstatic=bench",
    API / "oracle/bench.rs", "-o", OUT / "bench", cwd=ROOT / "rust")
run("uptime")
data = run(OUT / "bench", capture=True)
(OUT / "samples.csv").write_text(data)
print(data)
rows = list(csv.DictReader(data.splitlines()))
for key in ["rust_ns", "k_ns", "control_ns"]:
    values = sorted(int(r[key]) for r in rows)
    changes = sorted(100 * (int(r[key]) / int(r["rust_ns"]) - 1) for r in rows)
    print(key, values[7], "ns. Paired % at ranks 3, 8, 13",
          [round(changes[i], 2) for i in (2, 7, 12)])
