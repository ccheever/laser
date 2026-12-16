"""Regenerate the Rust observations, verify the joined source and exercise the ABI."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import statistics
import subprocess
import sys

HERE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HERE.parent / "oracle"))
from run import LASER, RUST, API, SOURCES, rust, run, verify, build
from harvest import harvest
from integrate import integrated, OUT
from leaf_mutations import mutate
from fault import join, encode

os.environ["TMPDIR"] = str(OUT)
os.chdir(HERE)
TARGETS = ("native64", "wasm32")


def compiler_commit():
    revision = os.environ.get("K_PIN") or os.environ.get("LASER_PIN", "")
    if not re.fullmatch("[0-9a-f]{40}", revision):
        raise RuntimeError("supply the Laser build revision in K_PIN or LASER_PIN")
    return revision


def library(src):
    path = OUT / "leaf.lsrk"
    path.write_text(src)
    counts = {"joined_sha256": hashlib.sha256(src.encode()).hexdigest()}
    for target in TARGETS:
        counts[target] = verify(path, target)
        args = (["--emit-abi", OUT, "--static-lib", OUT / "libleaf.a"]
                if target == "native64" else ["-o", OUT / "leaf.wasm"])
        build(path, target, args)
    counts["commands"] = [
        "laser verify leaf.lsrk --target={native64,wasm32} --lean --json",
        "laser build leaf.lsrk --target=native64 --release --lean --emit-abi . --static-lib libleaf.a",
        "laser build leaf.lsrk --target=wasm32 --release --lean -o leaf.wasm"]
    return counts


def vectors():
    run("rustc", *rust(), HERE / "oracle/vectors.rs", "-o", OUT / "vectors", cwd=RUST)
    return [list(map(json.loads, line.split("\t")))
            for line in run(OUT / "vectors", capture=True).splitlines()]


def replay(src, rows):
    test = OUT / "leaf_tests.lsrk"
    code = src + "\n" + Path("oracle/replay.lsrk").read_text()
    for i in range(0, len(rows), 30):
        literal = "".join(f"\\x{x:02x}" for x in encode(rows[i:i+30]))
        code += f'\npub fn test_la_leaf_{i}() -> bool:\n\treturn la_leaf_replay(b"{literal}")\n'
    test.write_text(code)
    report = json.loads(run(LASER, "test", test, "--target=native64", "--json", capture=True))
    assert report["ok"] and len(report["arms"]) == 3
    assert report["passed"] == 1 + (len(rows)+29)//30
    assert report["entry_errors"] == 0
    entry, = report["entries"]
    assert Path(entry["path"]).resolve() == test.resolve()
    assert entry["status"] == "complete" and not entry["error"]
    expected = {"test_la_leaf_contract"} | {f"test_la_leaf_{i}" for i in range(0, len(rows), 30)}
    assert {t["name"] for t in entry["tests"]} == expected
    assert all(t["status"] == "passed" for t in entry["tests"])
    print(report)
    return report


def differential(src):
    observed, counts = harvest()
    unique = [json.loads(r) for r in sorted(set(map(json.dumps, observed)))]
    stock = vectors()
    rows = stock + unique
    # Retain exact integer words including binary64 ratio bits. Compare before
    # building any oracle-specific K to catch an accidental reference edit.
    data = "".join(json.dumps(row, separators=(",", ":"))+"\n" for row in rows)
    (OUT / "vectors.jsonl").write_text(data)
    assert Path("oracle/vectors.jsonl").read_text() == data, "Rust vector drift"
    print(counts, len(rows), "vectors")
    test_src = src + "\n" + Path("oracle/private.lsrk").read_text()
    test = replay(test_src, rows)
    cases = OUT / "cases.bin"
    cases.write_bytes(encode(rows))
    module = OUT / "private.lsrk"
    module.write_text(test_src)
    wasm = OUT / "private.wasm"
    build(module, "wasm32", ["-o", wasm])
    script = HERE / "oracle/wasm.mjs"
    matched = int(run("node", script, wasm, cases, capture=True))
    assert matched == len(rows)
    print("wasm32 matched", matched, "vectors")
    compact = join(API, SOURCES, HERE, compact=True)
    module = OUT / "control.lsrk"
    module.write_text(compact)
    control = OUT / "control.wasm"
    build(module, "wasm32", ["-o", control])
    assert int(run("node", script, control, cases, capture=True)) == len(rows)
    refused = mutate(compact, OUT, cases, script)
    return dict(commands=[
        "cargo build --offline --locked --release -p exact-layout",
        "rustc --edition=2024 -Copt-level=3 -Cpanic=abort -Ccodegen-units=1 --extern exact_layout=<rlib> oracle/vectors.rs -o vectors",
        "./vectors", counts["command"],
        "laser test leaf_tests.lsrk --target=native64 --json",
        "laser build private.lsrk --target=wasm32 --release --lean -o private.wasm",
        "node oracle/wasm.mjs private.wasm cases.bin",
        "oracle/leaf_mutations.py builds each mutated K source with --target=wasm32 --release --lean and runs the same Node replay"],
        observations=counts, distinct_observations=len(unique), stock_vectors=len(stock),
        vectors=len(rows), sha256=hashlib.sha256(data.encode()).hexdigest(),
        tests=test, wasm32=matched, mutations_refused=len(refused), seeds=refused)


def bench():
    lib = OUT / "libbench_leaf.rlib"
    run("rustc", "--edition=2024", "--crate-type=rlib", "--crate-name=leaf_k", "-Copt-level=3",
        OUT / "leaf.rs", f"-Lnative={OUT}", "-lstatic=leaf", "-o", lib, cwd=RUST)
    # This link explicitly requests ThinLTO. Keep bitcode in its Rust
    # dependencies without changing the profile of any other suite.
    flags = rust(env={**os.environ, "CARGO_PROFILE_RELEASE_LTO": "thin"})
    run("rustc", *flags, "-Clto=thin", "--extern", f"leaf_k={lib}", HERE / "oracle/bench.rs",
        "-o", OUT / "bench", cwd=RUST)
    # Launch from the system timer so Python's pre-exec high-water mark
    # cannot dominate this small binary. Darwin reports bytes, GNU time KiB.
    timer = os.environ.get("TIME_TOOL", "time")
    darwin = sys.platform == "darwin"
    flags = ["-l"] if darwin else ["-f", "%M"]
    sample = subprocess.run([timer, *flags, OUT / "bench"], cwd=OUT, check=True,
                            env={**os.environ, "LC_ALL": "C"}, text=True, capture_output=True)
    data = sample.stdout
    (OUT / "rss").write_text(sample.stderr)
    if darwin:
        kib = int(re.search(r"(\d+)\s+maximum resident set size", sample.stderr)[1]) // 1024
    else:
        kib = int(sample.stderr.strip())
    print("constrained_metrics 100000 calls, pair 0 warmup")
    print("pair rust_ns k_ns checksum")
    print(data)
    samples = [list(map(int, row.split())) for row in data.splitlines()]
    result = dict(name="constrained_metrics", calls=100000, warmup_pairs=1,
                  columns=["pair", "rust_ns", "k_ns", "checksum"], samples=samples,
                  median_ns=[statistics.median(s[j] for s in samples[1:]) for j in (1, 2)],
                  combined_peak_rss_kib=kib,
                  input_words=14, output_words=11)
    print(result["median_ns"], "combined peak KiB", result["combined_peak_rss_kib"])
    (OUT / "bench.json").write_text(json.dumps(result, indent=2)+"\n")


def main():
    mode = sys.argv[1:]
    assert mode in ([], ["build"], ["bench"])
    src = join(API, SOURCES, HERE)
    checks = library(src)
    if mode == ["build"]:
        return
    if mode == ["bench"]:
        return bench()
    proof = differential(src)
    integration = integrated()
    evidence = dict(exact3=os.environ.get("EXACT3_PIN", "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),
                    laser=compiler_commit(), host=platform.platform(),
                    rustc=run("rustc", "--version", capture=True, cwd=RUST).strip(),
                    rung1=checks, rung2=proof, rung3=integration)
    write_evidence(evidence)


def write_evidence(evidence):
    # Laser report v2 includes the absolute path of the generated test file.
    for entry in evidence["rung2"]["tests"].get("entries", []):
        entry["path"] = Path(entry["path"]).name
    data = json.dumps(evidence, indent=2)+"\n"
    (OUT / "evidence.json").write_text(data)
    # The group runner removes the old report in its isolated target copy.
    if OUT.parent in HERE.parents and not (HERE / "evidence.json").exists():
        (HERE / "evidence.json").write_text(data)


if __name__ == "__main__":
    main()
