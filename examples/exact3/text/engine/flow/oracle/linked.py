"""Use the same adapter fragments and Cargo test comparison as the lead."""
import hashlib
import json
import os
import re
import shutil
from statistics import median

from run import commands, compiler_pin, here, laser, release, run, rust_pin, scratch
from workspace import dependency_paths, prepare, src
from integrate import suite
import runtime_calls
import stage
import dirty


def binding(instrument):
    native = scratch / "native"
    native.mkdir(exist_ok=True)
    shutil.copyfile(scratch / "abi/flow.rs", native / "engine.rs")
    if instrument:
        runtime_calls.instrument()
        path = native/"engine.rs"
        path.write_text(dirty.inject(path.read_text(),linked=True))
    run("llvm-ar", "rcsD", "libflow.a", "flow.o")
    run("rustc", "--crate-type=rlib", "--crate-name", "engine_k", "--edition=2021", "-O",
        "-L", "native=.", "-l", "static=flow", "native/engine.rs", "-o", "libengine_k.rlib")


def integrated():
    binding(True)
    run("rustc", "--crate-type=rlib", "--crate-name", "paragraph_k", "--edition=2021", "-O",
        "-L", "native=.", "-l", "static=paragraph", "paragraph/paragraph.rs", "-o", "libparagraph_k.rlib")
    dest = prepare("integrated")
    engine = dest / "text/engine/src"
    stage.stage(engine)
    # Work's accumulator is the only private input the owner needs across polls.
    work = engine / "work.rs"
    raw = work.read_text()
    assert raw.count("    steps: u8,") == 1
    work.write_text(raw.replace("    steps: u8,", "    pub(crate) steps: u8,"))
    for module in ("items.rs", "whitespace.rs"):
        original = (src / "text/engine/src" / module).read_text()
        marker = "#[cfg(test)]" if module == "items.rs" else "#[test]"
        assert (engine / module).read_text().endswith(original[original.index(marker):])
    for package in ("text/engine", "text/balance", "text/typeset"):
        for f in (src / package / "tests").rglob("*"):
            if f.is_file():
                assert f.read_bytes() == (dest / f.relative_to(src)).read_bytes()

    def linked_run(*args, cwd, env):
        flags = (f"--extern engine_k={scratch}/libengine_k.rlib "
                 f"--extern paragraph_k={scratch}/libparagraph_k.rlib -L native={scratch} -L dependency={scratch}")
        return run(*args, cwd=cwd, env=dict(env, RUSTFLAGS=flags, RUSTDOCFLAGS=flags))

    results = {}
    for package in ("exact-text", "exact-text-balance", "exact-text-typeset"):
        baseline = suite(run, scratch / "stock", package)
        actual = suite(linked_run, dest, package, True)
        assert actual == baseline and actual["passed"] > 0
        results[package] = actual
        print(package, actual, flush=True)
    results["hourly"] = suite(run, scratch / "stock", "exact-text", hourly=True)
    assert suite(linked_run, dest, "exact-text", True, True) == results["hourly"]
    results["supplemental_values"] = supplemental(dest, linked_run)
    results["dirty_fill"] = challenge(dest, linked_run)
    results["native"] = runtime_calls.audit(["flow"])
    return results


def challenge(dest, linked_run):
    lib = dest / "text/engine/src/lib.rs"
    original = lib.read_bytes()
    try:
        lib.write_bytes(original + b"""
#[test]
fn te_dirty_fill() {
    let answer = crate::whitespace::collapse_normal("a  b");
    assert_eq!(answer, "X b");
}
""")
        out = linked_run("cargo","test","--locked","--offline","-p","exact-text",
                         "--lib","te_dirty_fill",cwd=dest,env=dict(os.environ,TE_TEST_DIRTY="1"))
        assert "1 passed" in out
        return "X b"
    finally:
        lib.write_bytes(original)


def supplemental(dest, linked_run):
    traces = []
    for workspace, invoke in ((scratch / "stock", run), (dest, linked_run)):
        lib = workspace / "text/engine/src/lib.rs"
        original = lib.read_bytes()
        try:
            lib.write_bytes(original + (here / "flow/oracle/audit_cases.rs").read_bytes()
                            + (here / "flow/oracle/probe.rs").read_bytes())
            out = invoke("cargo", "test", "--locked", "--offline", "-p", "exact-text",
                         "--lib", "te_record_flow", "--", "--nocapture", cwd=workspace, env=os.environ)
            trace, = re.findall(r"FLOW_TRACE (\[[^\n]+\])", out)
            traces.append(json.loads(trace))
        finally:
            lib.write_bytes(original)
    assert traces[0] == traces[1]
    return len(traces[0])


def bench(source):
    pin = compiler_pin()
    rustc = run("rustc", "--version").strip()
    deps = dependency_paths(run, prepare("stock"))
    (scratch / "flow.lsrk").write_text(source)
    run(laser, "build", "flow.lsrk", "--lean", "--target=native64", "--release", "--emit-abi", "abi")
    run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-c", "abi/flow.c", "-o", "flow.o")
    binding(False)
    cases = {}
    for unit in ("ns", "peak_bytes"):
        extra = ["--cfg", "meter"] if unit == "peak_bytes" else []
        run("rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin",
            "-C", "codegen-units=1", *deps, "--extern", "engine_k=libengine_k.rlib",
            "--extern", f"exact_text={release}/libexact_text.rlib",
            "--extern", f"exact_layout={release}/libexact_layout.rlib",
            *extra, here / "oracle/cow_profile.rs", "-o", "profile")
        for line in run("./profile").splitlines():
            print(unit, line)
            kind, label, *fields = line.split()
            case = cases.setdefault(label, {})
            values = list(map(int, fields))
            if kind == "inputs":
                assert case.setdefault("inputs_and_copies", values) == values
                case[unit] = []
            else:
                assert kind == "row" and len(values) == 4
                case[unit].append(values)
    assert pin == compiler_pin() and set(cases) == {"clean", "dirty"}
    for case in cases.values():
        assert len(case["ns"]) == len(case["peak_bytes"]) == 21
        case["median_ns"] = list(map(median, zip(*case["ns"])))
        case["peak"] = list(map(max, zip(*case["peak_bytes"])))
    result = dict(compiler_pin=pin, rustc=rustc, rust_pin=rust_pin, cases=cases,
                  order=["stock", "integrated", "eager", "stock_control"], commands=commands,
                  sha256=hashlib.sha256(source.encode()).hexdigest())
    (here / "flow/bench.json").write_text(json.dumps(result, indent=2)+"\n")
