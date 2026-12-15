"""Time the public preparation and layout caller with each engine."""
import hashlib
import os
from assemble import here, scratch
from integrate import stage
from workspace import dependency_paths


def layout(run, stock_release, stock_deps):
    dest = stage("bench_integrated")
    target = scratch / "bench_target"
    flags = (f"--extern engine_k={scratch}/libengine_k.rlib --extern release_k={scratch}/librelease_k.rlib --extern scan_k={scratch}/libscan_bench.rlib"
             f" -L native={scratch} -L dependency={scratch}")
    hybrid_deps = dependency_paths(run, dest, dict(os.environ, CARGO_TARGET_DIR=str(target), RUSTFLAGS=flags))
    result = {name:{} for name in ("layout", "cancel_2048", "cancel_8192", "cancel_65536")}
    for kind in ("ns", "peak_bytes"):
        for name, lib in (("stock", stock_release), ("hybrid", target / "release")):
            deps = stock_deps if name == "stock" else hybrid_deps
            extra = ["--cfg", "meter"] if kind == "peak_bytes" else []
            if name == "hybrid":
                extra += ["-l", "static=measured" if kind == "peak_bytes" else "static=scan"]
            run("rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin", "-C", "codegen-units=1",
                *deps, "-L", "dependency=.", "-L", "native=.",
                "--extern", f"exact_text={lib}/libexact_text.rlib", "--extern", f"exact_layout={lib}/libexact_layout.rlib",
                here / "oracle/layout_bench.rs", *extra, "-o", "layout_"+name)
        a = run("./layout_stock", "stock.out")
        b = run("./layout_hybrid", "hybrid.out")
        assert int(a) == int(b) and int(a) > 0
        reference = (scratch / "stock.out").read_bytes()
        assert reference and reference == (scratch / "hybrid.out").read_bytes()
        result["layout"]["lines"] = int(a)
        result["layout"]["sha256"] = hashlib.sha256(reference).hexdigest()
        print(kind, "case,i,rust,k,control")
        for values in result.values():
            values[kind] = []
        for i in range(21):
            order = (0, 1, 2) if i%2 == 0 else (2, 1, 0)
            row = [0, 0, 0]
            for column in order:
                row[column] = list(map(int, run("./layout_hybrid" if column == 1 else "./layout_stock").split()))
                assert len(row[column]) == len(result)
            for name, triple in zip(result, zip(*row)):
                print(f"{name},{i}", *triple, sep=",", flush=True)
                result[name][kind].append(triple)
    return result
