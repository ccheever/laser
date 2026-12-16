"""Rebuild from the pin and refuse stale evidence."""
import combined
import inventory
import base_vendor
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import linear
import join
import sides
import paint
import stack
import palette
import urls
import shutil
from adapter.run import integrated

scratch = Path(os.environ["TMPDIR"])
rust = Path(os.environ["RUST_TREE"]).resolve()
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
release = target / "release"
laser = os.environ["LASER"]
abi = scratch / "abi"
pins = Path(os.environ["KPORT"]) if os.environ.get("KPORT") else None
compiler_pin = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
report = dict(exact3=os.environ["EXACT3_PIN"],
              compiler=compiler_pin, host=platform.platform(), passed=False, rungs={})


def run(*args, cwd=None, refusal=False):
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                       text=True)
    if refusal:
        if p.returncode and "FAIL test_ce_" in p.stdout and "3-arm parity" in p.stdout:
            return p.stdout
        raise RuntimeError(f"mutation did not fail a value test: {p.stdout[-800:]}")
    if p.returncode:
        print(p.stdout[-4000:], file=sys.stderr)
        p.check_returncode()
    return p.stdout


def failure(error):
    # A failed capture can precede every test count. Keep the compiler
    # diagnostic with the snapshot even when no stage completed.
    detail = dict(kind=type(error).__name__, message=str(error)[-4000:])
    if isinstance(error, subprocess.CalledProcessError):
        detail.update(exit=error.returncode, output=(error.stdout or '')[-4000:])
    return detail


def compiler_hash():
    digest = hashlib.sha256()
    with open(laser, "rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def check_pins():
    if pins and (pins / "compiler-pin").exists():
        for name, expected in (("compiler", compiler_pin), ("exact3", report["exact3"])):
            observed = (pins / (name + "-pin")).read_text().strip()
            if observed != expected:
                raise RuntimeError(f"{name} pin changed during check from {expected} to {observed}")
    if "compiler_sha256" in report:
        observed = compiler_hash()
        if observed != report["compiler_sha256"]:
            raise RuntimeError(f"compiler binary changed during check to {observed}")


def source_check(*, aggregate=True):
    report["rustc"] = run("rustc", "--version", cwd=rust).strip()
    assert report["rustc"].startswith("rustc 1.100.1 ")
    report["compiler_sha256"] = compiler_hash()
    report["commands"] = ["rustc --version", "read compiler-pin and exact3-pin", "sha256sum $LASER"]
    rows = inventory.inventory()
    digest = hashlib.sha256()
    for row in rows:
        data = (rust / row["rust_path"]).read_bytes()
        assert data.count(b"\n") + 1 == int(row["rust_lines"])
        digest.update(data)
    paths = [row['rust_path'] for row in rows]
    with open("GROUPS.tsv") as f:
        groups = list(csv.DictReader(f, delimiter='\t'))
    assert sorted(paths) == sorted(p for g in groups for p in g['paths'].split(','))
    if aggregate:
        report["coverage"] = inventory.totals(inventory.aggregate(rows, groups))
    assert len(set(paths)) == len(paths) == 116
    assert digest.hexdigest() == "579d3f9fa765317c1731ea69e321018d612f4702db58ff56cf3e490d8a3993e3"
    report.update(source_sha256=digest.hexdigest(), files=len(rows))
    check_pins()


def build(name, source):
    src = scratch / (name + ".lsrk")
    src.write_text(source)
    entry = dict(commands=[])
    for arch in ("native64", "wasm32"):
        flags = ["--lean", "--target=" + arch]
        stats = json.loads(run(laser, "verify", src, *flags, "--json"))
        assert stats["ok"] and stats["lean_certify_ok"] and stats["verification_mode"] == "lean4"
        ok = stats["lean_approved_sites"]
        entry[arch] = dict(approved=ok, residual=stats["lean_total_sites"] - ok)
        out = ["-o", scratch / (name + ".wasm")] if arch == "wasm32" else [
            "--emit-abi", abi, "--static-lib", abi / ("lib" + name + ".a")]
        # Owner selection supplies the native target. Verify both targets
        # explicitly and keep the ordinary Wasm export build.
        session = name == "combined" and arch == "native64" and "\nowner CeSnapshotMount:" in source
        build_flags = ["--lean", "--owner", "CeSnapshotMount"] if session else flags
        run(laser, "build", src, *build_flags, "--release", *out)
        entry["commands"] += [
            f"laser verify {src.name} --lean --target={arch} --json",
            f"laser build {src.name} {' '.join(build_flags)} --release " +
            (f"-o {name}.wasm" if arch == "wasm32" else f"--emit-abi abi --static-lib abi/lib{name}.a")]
    report["rungs"].setdefault(1, {})[name] = entry
    print(name, entry, flush=True)


def rust_build():
    run("cargo", "build", "--offline", "--locked", "--release", "-p", "exact-core-engine", cwd=rust)
    compiler = run("rustup", "which", "rustc", cwd=rust).strip()
    dirs = [release / "deps", *release.glob("build/*/*/out")]
    os.environ["CE_BINDINGS"] = str(abi / "paint.rs")
    run(compiler, "--edition", "2021", "-Awarnings", "-O", "-Cpanic=abort", "-Clto=off",
        "oracle/inset.rs", "-L", abi, "-l", "static=paint",
        "--extern", f"exact_core_engine={release}/libexact_core_engine.rlib",
        *[a for d in dirs if d.exists() for a in ("-L", d)], "-o", scratch / "inset")


def replay(name, source, tests, mutations):
    src = scratch / (name + "_test.lsrk")
    src.write_text(source + tests)
    text = run(laser, "test", src)
    print(text.strip(), flush=True)
    a, b = map(int, re.search(r'(\d+)/(\d+) passed', text).groups())
    assert a == b and a > 0
    wasm = src.with_suffix('.wasm')
    run(laser, "build", src, "--lean", "--target=wasm32", "--release", "-o", wasm)
    wasm_tests = int(run("node", "oracle/wasm_test.js", wasm))
    assert a == wasm_tests, (name, a, wasm_tests)
    refused = []
    for label, old, new in mutations:
        check_pins()
        assert source.count(old) == 1, (label, old)
        src.write_text(source.replace(old, new) + tests)
        run(laser, "test", src, refusal=True)
        refused.append(label)
    src.write_text(source + tests)
    check_pins()
    result = dict(commands=[f"laser test {src.name}", "repeat for each source mutation"],
                  tests=a, arms=["Native -O3", "forced ASan/UBSan", "Pilot"], refused=refused)
    result.update(wasm_tests=wasm_tests)
    result["commands"] += [f"laser build {src.name} --lean --target=wasm32 --release -o {wasm.name}",
                           f"node oracle/wasm_test.js {wasm.name}"]
    report["rungs"].setdefault(2, {})[name] = result
    return result


def inset_cases(rows):
    tests = ""
    for i in range(0, len(rows), 16):
        tests += f"\n@export_abi\nfn test_ce_inset_{i}() -> bool:\n"
        for row in rows[i:i+16]:
            arg, mode, answer = row.split("\t")
            tests += f"\tif ce_inset_rgba(rgba:0x{arg},shadowed:{mode})!=0x{answer}: return false\n"
        tests += "\treturn true\n"
    return tests + """
@export_abi
fn test_ce_scale_and_black() -> bool:
	let gain: f32=2.0
	if ce_scale(channel:255,factor:gain)!=255: return false
	return ce_shade(rgba:137,light:false)==137
"""


def inset(source):
    text = run(scratch / "inset")
    assert text == Path("oracle/inset.tsv").read_text()
    rows = text.splitlines()
    tests = inset_cases(rows)
    entry = replay("inset", source, tests, [
        ("black", "0x54545400", "0x53545400"),
        ("alpha", "rgba&255", "rgba&254"),
        ("shadow", "if shadowed: return once", "if not shadowed: return once"),
        ("equal threshold", "lum<=low", "lum<low"),
        ("low threshold", "0.014443844", "0.015"),
        ("high threshold", "0.83077", "0.82"),
        ("clamp", "high=one", "high=0.99"),
        ("scale", "255.99998", "255.0"),
        ("dark", "v-cut", "v+cut"),
    ])
    entry["commands"] += ["cargo build --offline --locked --release -p exact-core-engine",
                          "rustc oracle/inset.rs (see rust_build)", "inset", "inset exhaustive",
                          "node oracle/wasm.js paint.wasm"]
    entry["vectors"] = len(rows)
    entry["native_comparisons"] = int(run(scratch / "inset", "exhaustive").split()[0])
    entry["wasm"] = int(run("node", "oracle/wasm.js", scratch / "paint.wasm"))
    assert entry["wasm"] == len(rows) and entry["native_comparisons"] == 33554432


def sibling():
    stage = scratch / "sibling"
    stage.mkdir(exist_ok=True)
    for f in ("types.lsrk", "paint/packing.lsrk", "oracle/import_test.lsrk"):
        shutil.copy(f, stage)
    output = run(laser, "test", stage / "import_test.lsrk")
    assert "1/1 passed" in output and "3-arm parity" in output
    report["sibling"] = dict(command="laser test import_test.lsrk", tests=1)
    print(output.strip(), flush=True)


def main(bench):
    report['base'] = base_vendor.audit()
    source_check()
    if sys.argv[1:] == ['seams']:
        report["passed"] = combined.check(sys.modules[__name__], False)
        check_pins()
        if not report["passed"]:
            raise SystemExit("Shared interface check failed")
        return
    if not bench:
        linear.test(sys.modules[__name__])
    source = "\n".join(Path(f"paint/{part}.lsrk").read_text() for part in ["linear", "inset"])
    joined = bench or combined.check(sys.modules[__name__], not sys.argv[1:])
    build("paint", join.engine)
    rust_build()
    if bench:
        print(run(scratch / "inset", "bench"), end="")
        return
    inset(source)
    paint.test(sys.modules[__name__], join.paint)
    build("sides", join.sides)
    sides.test(sys.modules[__name__], join.sides)
    sibling()
    stack.test(sys.modules[__name__], join.stack)
    urls.test(sys.modules[__name__])
    palette.test(sys.modules[__name__], join.paint)
    check_pins()
    report["differential_passed"] = True
    if sys.argv[1:] == ["differential"]:
        report["passed"] = joined
        if not joined:
            raise SystemExit("Failed to assemble the combined crate")
        return
    if 'combined' not in report["rungs"][1]:
        raise SystemExit("No fresh joined library for the integrated check. See evidence.json.")
    integrated(sys.modules[__name__])
    check_pins()
    report["passed"] = joined and report["rungs"][3]["passed"]
    if not joined:
        raise SystemExit("The combined check failed. See evidence.json for group and join results.")
    if not report["passed"]:
        raise SystemExit("Rung 3 blocked. See evidence.json for the stock Rust error and separate diagnostic.")


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["differential"], ["joined"], ["bench"], ["seams"]):
        raise SystemExit("usage: ./check.sh [differential|joined|bench|seams]")
    report["mode"] = sys.argv[1] if sys.argv[1:] else "full"
    bench = sys.argv[1:] == ["bench"]
    try:
        main(bench)
    except Exception as error:
        report['passed'] = False
        report['failure'] = failure(error)
        raise
    finally:
        if not bench:
            Path("evidence.json").write_text(json.dumps(report, indent=2) + "\n")
