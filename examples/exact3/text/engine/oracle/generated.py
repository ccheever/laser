"""Build an independent native comparison for generated Unicode inputs."""
import hashlib
import json
import sys
from statistics import median
from run import (run, prepare, dependency_paths, integrated, scratch, here, oracle,
                 pin, compiler_pin, commands, release, rust_pin, laser)

profile = sys.argv[1:] == ["profile"]
evidence = here / ("cow-profile.json" if profile else "generated.json")
evidence.write_text('{"ok":false}\n')
rustc = run("rustc", "--version").strip()
assert rustc.startswith("rustc 1.100.1 ")
deps = dependency_paths(run, prepare("generated_stock"))
integrated()
source = hashlib.sha256((scratch/"engine.lsrk").read_bytes()).hexdigest()
run(laser, "build", "engine.lsrk", "--lean", "--target=native64", "--release",
    "--emit-abi", "generated_abi")
run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-c", "generated_abi/engine.c",
    "-o", "generated.o")
run("llvm-ar", "rcsD", "libgenerated.a", "generated.o")
run("rustc", "--crate-type=rlib", "--crate-name", "engine_k", "--edition=2021", "-O",
    "-L", "native=.", "-l", "static=generated", "generated_abi/engine.rs", "-o", "libgenerated.rlib")
common = ["rustc", "--edition=2021", "-O", "-C", "panic=abort", "-C", "lto=thin",
          "-C", "codegen-units=1", *deps, "--extern", "engine_k=libgenerated.rlib",
          "--extern", f"exact_text={release}/libexact_text.rlib"]
if profile:
    counts = {"order": ["stock", "integrated", "eager", "stock_control"], "cases": {}}
    run(*common, "--cfg", "edge_profile", oracle/"edge_bench.rs", "-o", "edge_profile")
    calls = json.loads(run("./edge_profile"))
    assert len(calls) == 5 and calls[0] == 3 * 3101 and min(calls) > 0
    counts["edge_calls"] = dict(zip(("begin", "lower", "upper", "ties", "successor"), calls))
    print("edge calls", counts["edge_calls"], flush=True)
    for unit in ("ns", "peak_bytes"):
        extra = ["--cfg", "meter"] if unit == "peak_bytes" else []
        run(*common, *extra, "--extern", f"exact_layout={release}/libexact_layout.rlib",
            oracle/"cow_profile.rs", "-o", "cow_profile")
        for line in run("./cow_profile").splitlines():
            kind, name, *fields = line.split()
            values = list(map(int, fields))
            case = counts["cases"].setdefault(name, {})
            if kind == "inputs":
                assert case.setdefault("inputs_and_copies", values) == values
                case[unit] = []
            else:
                assert kind == "row" and len(values) == 4
                case[unit].append(values)
    assert set(counts["cases"]) == {"clean", "dirty"}
    for name, case in counts["cases"].items():
        assert len(case["ns"]) == len(case["peak_bytes"]) == 21
        for a,b,key in [(1,0,"integrated"), (2,0,"eager"), (2,1,"eager_vs_integrated"), (3,0,"noise")]:
            delta = sorted(100*(r[a]/r[b]-1) for r in case["ns"])
            case[key+"_pct"] = [round(delta[i], 2) for i in (4,10,16)]
        case["peak"] = list(map(max, zip(*case["peak_bytes"])))
        case["median_ns"] = list(map(median, zip(*case["ns"])))
        print(name, {k:v for k,v in case.items() if k not in ("ns","peak_bytes")})
else:
    run(*common, "--cfg", "generated", "--extern", f"exact_text_tables={release}/libexact_text_tables.rlib",
        oracle/"record.rs", "-o", "generated_cases")
    counts = json.loads(run("./generated_cases"))
    print(counts, flush=True)
    assert counts["valid"] >= 1_000_000 and counts["invalid"] >= 256
assert pin == compiler_pin()
evidence.write_text(json.dumps(dict(ok=True, compiler_pin=pin, rust_pin=rust_pin,
    rustc=rustc, sha256=source, commands=commands, **counts), indent=2)+"\n")
