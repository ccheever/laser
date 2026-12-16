import csv
import os
from run import API, OUT, RUST, build, join, run, rust

src = OUT / "bench.lsrk"
src.write_text(join(["oracle/bench.lsrk"]))
lib = OUT / "libbench.a"
build(src, "native64", ["--emit-abi", OUT, "--static-lib", lib])
print("K library unresolved symbols", run("nm", "-u", lib, capture=True))
os.environ["LA_BINDING"] = str(OUT / "bench.rs")
run("rustc", *rust(env={**os.environ, "CARGO_PROFILE_RELEASE_LTO": "thin"}), "-Clto=thin", f"-Lnative={OUT}", "-lstatic=bench",
    API / "oracle/bench.rs", "-o", OUT / "bench", cwd=RUST)
run("uptime")
wire = OUT / "bench.bin"
data = run(OUT / "bench", wire, capture=True)
(OUT / "samples.csv").write_text(data)
print(data)
rows = list(csv.DictReader(data.splitlines()))
for key in ["rust_ns", "k_ns", "control_ns"]:
    values = sorted(int(r[key]) for r in rows)
    changes = sorted(100 * (int(r[key]) / int(r["rust_ns"]) - 1) for r in rows)
    print(key, values[7], "ns. Paired % at ranks 3, 8, 13",
          [round(changes[i], 2) for i in (2, 7, 12)])

wasm = OUT / "bench.wasm"
build(src, "wasm32", ["-o", wasm])
run("node", API / "oracle/bench.mjs", wasm, wire)
