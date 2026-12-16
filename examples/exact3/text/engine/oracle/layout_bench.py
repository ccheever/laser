"""Time the public preparation and layout caller with each engine."""
import hashlib
import os
from assemble import here, scratch
from integrate import stage
from workspace import dependency_paths


def layout(run, stock_release, stock_deps):
    dest = stage("bench_integrated")
    target = scratch / "bench_target"
    flags = (f"--extern engine_k={scratch}/libengine_k.rlib --extern release_k={scratch}/librelease_k.rlib --extern scan_k={scratch}/libscan_bench.rlib --extern paragraph_k={scratch}/libparagraph_k.rlib"
             f" -L native={scratch} -L dependency={scratch}")
    hybrid_deps = dependency_paths(run, dest, dict(os.environ, CARGO_TARGET_DIR=str(target), RUSTFLAGS=flags))
    result = {name:{} for name in ("layout", "cancel_2048", "cancel_8192", "cancel_65536", "phase_one", "normal_cow", "collect_items", "bidi", "itemize", "prepare", "paint_lines", "min_content", "walk", "edit_32", "paint_512_places", "nested_items", "boxed_layout")}
    for kind in ("ns", "peak_bytes"):
        for name, lib in (("stock", stock_release), ("hybrid", target / "release")):
            deps = stock_deps if name == "stock" else hybrid_deps
            extra = ["--cfg", "meter"] if kind == "peak_bytes" else []
            if name == "hybrid":
                extra += ["-l", "static=measured" if kind == "peak_bytes" else "static=scan"]
            if name == "hybrid" and kind != "peak_bytes":
                extra += ["-l", "static=paragraph"]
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
        flow = (scratch / "stock.out.flow").read_bytes()
        assert flow and flow == (scratch / "hybrid.out.flow").read_bytes()
        result["phase_one"]["sha256"] = hashlib.sha256(flow).hexdigest()
        detail = (scratch / "stock.out.detail").read_bytes()
        assert detail and detail == (scratch / "hybrid.out.detail").read_bytes()
        result["prepare"]["sha256"] = hashlib.sha256(detail).hexdigest()
        nested = (scratch / "stock.out.nested").read_bytes()
        assert nested and nested == (scratch / "hybrid.out.nested").read_bytes()
        result["nested_items"]["sha256"] = hashlib.sha256(nested).hexdigest()
        boxes = (scratch / "stock.out.boxes").read_bytes()
        assert boxes and boxes == (scratch / "hybrid.out.boxes").read_bytes()
        result["boxed_layout"]["sha256"] = hashlib.sha256(boxes).hexdigest()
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
