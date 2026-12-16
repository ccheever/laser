"""Keep paired raw times and peak live allocation measurements."""
import hashlib
import json
import os
from workspace import prepare, dependency_paths
import parts
import scan
import retire
from statistics import median
from integrate import link, stage
from layout_bench import layout
from assemble import scratch, here, assemble, integrated


# Bit order is checked by the two metered executables after their workloads.
owners = ("parts", "scan", "paragraph", "store", "te_direction", "te_css", "buffer")


def layout_bindings(run):
    # Stage the same Rust callers as the integration run. Keep the binding
    # crates independent of their C archives until the final link, so that
    # both the item store and the paragraph can use the heap meter.
    dest = stage("bench_integrated")
    glyph = dest/"itemize_owner/lib.rs"
    directive = '#[link(name="itemize_buffer",kind="static")] extern "C" {}'
    wrapper = glyph.read_text()
    assert wrapper.count(directive) == 1
    glyph.write_text(wrapper.replace(directive, ""))
    paragraph = scratch/"paragraph/paragraph.rs"
    directive = '#[link(name="store",kind="static")] extern "C" {}'
    source = paragraph.read_text()
    assert source.count(directive) == 1
    (paragraph.parent/"bench.rs").write_text(source.replace(directive, ""))
    run("rustc", "--crate-type=rlib", "--crate-name", "paragraph_k", "--edition=2021", "-O",
        "paragraph/bench.rs", "-o", "libparagraph_k.rlib")
    # The group stage adds return witnesses for the call audit. Re-emit
    # the uninstrumented Rust bindings from those exact K units for timing.
    for name, owner in (("te_direction", "TeDirectionOwner"), ("te_css", "TeCssOwner")):
        c = scratch/name/(name+".c")
        previous = c.read_bytes()
        run(os.environ["LASER"], "build", name+".lsrk", "--owner", owner, "--lean", "--release",
            "--emit-abi", name, "--static-lib", "lib"+name+".a")
        binding = name+"/"+name+".rs"
        assert c.read_bytes() == previous and "/called/" not in (scratch/binding).read_text()
        run("rustc", "--crate-type=rlib", "--crate-name", name, "--edition=2021", "-O",
            binding, "-o", "lib"+name+".rlib")
    return dest


def meter_owners(run):
    objects = []
    for index, name in enumerate(owners):
        obj = "measured_"+name+".o"
        folder = "glyph_owner" if name=="buffer" else name
        run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-DTE_OWNER="+str(1 << index),
            "-include", here/"oracle/meter.h", "-c", folder+"/"+name+".c", "-o", obj)
        objects.append(obj)
    (scratch/"libmeasured.a").unlink(missing_ok=True)
    run("llvm-ar", "rcsD", "libmeasured.a", *objects)


def bench(run, release):
    stock = prepare("stock")
    deps = dependency_paths(run, stock)
    engine = assemble(windows=False)
    source = integrated()
    run(os.environ["LASER"], "build", "engine.lsrk", "--lean", "--release",
        "--target=native64", "--emit-abi", "native")
    retire.build(run)
    link(run)
    parts.owner(run)
    scan.build(run, engine)
    import groups
    groups.paragraph(run)
    dest = layout_bindings(run)
    meter_owners(run)
    run("rustc", "--crate-type=rlib", "--crate-name", "scan_bench", "--edition=2021", "-O",
        "scan/scan.rs", "-o", "libscan_bench.rlib")
    work = (stock / "text/engine/src/work.rs").read_text()
    (scratch / "stock_work.rs").write_text(work.replace("//!", "//") + (here / "oracle/work_bench.rs").read_text())
    # Same Rust predicates, same sliding lookahead and checked destination as K.
    raw = (stock / "text/engine/src/linebreak.rs").read_text()
    stream = raw[:raw.index("async fn tokens(")] + raw[raw.index("#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]"):raw.index("pub struct Opportunity")].rsplit("#[derive", 1)[0]
    (scratch / "stream.rs").write_text(stream[stream.index("#[cfg("):] + (here / "oracle/stream.rs").read_text())
    from run import compiler_pin, pin, rust_pin
    result = dict(compiler_pin=pin, rust_pin=rust_pin, rustc=run("rustc", "--version").strip(),
                  sha256=hashlib.sha256(source.encode()).hexdigest(),
                  owners={name:hashlib.sha256((scratch/(name+".lsrk")).read_bytes()).hexdigest()
                          for name in owners},
                  before=run("uptime").strip(), cases={})
    for kind in ("ns", "peak_bytes"):
        extra = (["--cfg", "meter", "-l", "static=measured"] if kind == "peak_bytes"
                 else ["-l", "static=parts", "-l", "static=scan"])
        run("rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin", "-C", "codegen-units=1",
            *deps, "-L", "native=.", "--extern", "engine_k=libengine_k.rlib",
            "--extern", "scan_k=libscan_bench.rlib", "--extern", "release_k=librelease_k.rlib",
            "--extern", f"exact_layout={release}/libexact_layout.rlib",
            "--extern", f"exact_text={release}/libexact_text.rlib", "--extern",
            f"exact_text_tables={release}/libexact_text_tables.rlib", here / "oracle/bench.rs",
            *extra, "-o", "bench")
        output = run("./bench")
        print(kind, "case,i,rust,k,control")
        print(output, end="")
        for line in output.splitlines():
            name, i, *row = line.split(",")
            rows = result["cases"].setdefault(name, {}).setdefault(kind, [])
            assert int(i) == len(rows)
            rows.append(list(map(int, row)))
    result["cases"].update(layout(run, release, deps, dest, owners))
    for name, case in result["cases"].items():
        assert len(case["ns"]) == len(case["peak_bytes"]) == 21
        for column, label in ((1,"k"),(2,"noise")):
            delta = sorted(100*(r[column]/r[0]-1) for r in case["ns"])
            case[label+"_pct"] = [round(delta[i], 2) for i in (4,10,16)]
        case["median_ns"] = list(map(median, zip(*case["ns"])))
        case["peak"] = list(map(max, zip(*case["peak_bytes"])))
        print(name, {k:v for k,v in case.items() if k not in ("ns","peak_bytes")})
    result["after"] = run("uptime").strip()
    assert compiler_pin() == pin
    (here / "bench.json").write_text(json.dumps(result, separators=(",",":"))+"\n")
