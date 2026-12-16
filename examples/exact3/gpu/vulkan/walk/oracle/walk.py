"""Run the present owner's fixed corpus, the walk probes and a portable overlay."""
import csv
import json
import os
import platform
import re
import sys
import shutil
from contextlib import contextmanager
from pathlib import Path

here = Path.cwd()
sys.path.append(str(here.parent / "oracle"))
# The shared checker binds a group's name and paths at import time.
os.chdir(here.parent / "present")
bench = sys.argv[1:] == ["bench"]
k_only = sys.argv[1:] == ["k-only"]
if bench or k_only:
    sys.argv.pop()
if k_only:
    # group.py requires a path at import time. No Rust inputs are read.
    os.environ["RUST_TREE"] = str(Path(os.environ["S"]) / "no-reference")

import group as g
if k_only:
    del os.environ["RUST_TREE"]
import fault_run
import driver
import faults
import idle
import integrate
import model
import walk_bench


def present_sweep():
    # Match the lead's history against our own generated input files.
    files = fault_run.original("present", "present", g.S)
    key = "present/present"
    saved = json.loads(Path("../oracle/previous-sweeps.json").read_text())[key]
    if fault_run.historical(key, saved, files):
        return {**saved["results"], "compiler": saved["compiler"],
                "inputs_sha256": saved["inputs_sha256"]}
    from sweeps import recipe
    files, cmds = recipe("present", "present", files)
    result, bad = fault_run.campaign("walk/present", "present.lsrk", files, cmds)
    assert not bad, bad
    return result


@contextmanager
def test_workspace():
    # Cargo also compiles the Linux library, which cannot see the test
    # binary's --extern or compare! macro. Keep its modules uninstrumented.
    original = g.rust
    reference = g.S / "reference"
    if reference.exists():
        shutil.rmtree(reference)
    shutil.copytree(original / "gpu", reference / "gpu", ignore=shutil.ignore_patterns(".git", "target"))
    crate = reference / "gpu/vulkan"
    shutil.copytree(crate / "src", crate / "stock")
    with (crate / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[lib]\npath = "stock/lib.rs"\n')
    g.rust = reference
    try:
        yield
    finally:
        g.rust = original


def present(data):
    data["lean"], entries = g.build()
    with test_workspace():
        data["native"] = g.native(entries)
    src = (g.rust / "gpu/vulkan/tests/presentation.rs").read_text()
    names = re.findall(r"(?m)^#\[test\]\n(?:#\[.*?\]\n)*fn (\w+)\(", src)
    actual = [case for case in data["native"]["cases"] if "::" not in case]
    assert names and sorted(names) == sorted(actual), (names, actual)
    data["top_level"] = actual
    build = (g.S / "cargo.log").read_text()
    library = g.S / "gpu/vulkan/stock/lib.rs"
    assert any(a.get("target", {}).get("src_path") == str(library)
               for a in map(json.loads, build.splitlines()))
    for path in (g.rust / "gpu/vulkan/src").rglob("*.rs"):
        assert path.read_bytes() == (library.parent / path.relative_to(g.rust / "gpu/vulkan/src")).read_bytes()
    binary = next(a["executable"] for a in map(json.loads, build.splitlines())
                  if a.get("executable") and a["target"]["name"] == "gv_present")
    for entry in ("gv_present_queued", "gv_present_extent"):
        g.run([binary, "--exact", "blocking_presentation_sample", "--test-threads=1", "--nocapture"],
              "control-"+entry, (85,), {"GV_BYPASS":entry, "GV_FATAL_DIFF":"1"})
        assert "differential "+entry in (g.S / ("control-"+entry+".log")).read_text()
    data["replay"] = g.replay(entries)
    data["mutations"] = present_sweep()
    data["driver"] = driver.driver(g, here)


def fixed_entries():
    return sorted({json.loads(row)[0] for row in Path("oracle/vectors").read_text().splitlines()})


def standalone(data):
    unit = g.S / "unit.lsrk"
    shutil.copyfile("present.lsrk", unit)
    out = g.run([g.laser, "build", unit, "--release", "--lean", "--static-lib", g.S / "libunit.a"], "lean")
    yes, total = map(int, re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean", out).groups())
    data["lean"] = dict(approved=yes, total=total, residual=total-yes)
    data["replay"] = g.replay(fixed_entries())
    os.chdir(here)
    data["joined"] = model.build(g, here, k_only=True)
    data["walk"] = g.replay(fixed_entries())
    data["wasm"] = faults.wasm(g, data["walk"])
    data["commands"] = g.commands
    (g.S / "k-only.json").write_text(json.dumps(data, indent=2)+"\n")


def coverage():
    vulkan = here.parent
    groups = (vulkan / "GROUPS.tsv").read_text().splitlines()
    paths = next(line.split("\t")[1].split(",") for line in groups if line.startswith("walk\t"))
    with (here / "coverage.csv").open() as handle:
        rows = list(csv.DictReader(handle))
    assert sorted(row["rust_path"] for row in rows) == sorted(paths)
    totals = {}
    for row in rows:
        path = row["rust_path"]
        lines = (g.rust / path).read_bytes().count(b"\n")
        assert lines == int(row["rust_lines"]) and row["kind"] == "test"
        expected = "partial" if "/support/" in path else "replayed"
        assert row["rung"] == "2" and row["status"] == expected
        assert all((here / k).is_file() for k in row["k_paths"].split())
        counts = totals.setdefault(expected, dict(files=0, lines=0))
        counts["files"] += 1
        counts["lines"] += lines
    for ledger in vulkan.rglob("coverage.csv"):
        if ledger.parent != here:
            with ledger.open() as handle:
                assert not any(row.get("rust_path") in paths for row in csv.DictReader(handle)), ledger
    return totals


def main():
    assert g.mode == "check"
    if bench:
        with test_workspace():
            return walk_bench.benchmark(g, here)
    version = g.run([g.laser, "--version"], "compiler").strip()
    compiler = re.search(r"\bgit=([0-9a-f]{40})\b", version)[1]
    assert compiler == os.environ["K_PIN"]
    data = dict(compiler=compiler, host=platform.system()+" "+platform.machine(), laser=version)
    if k_only:
        return standalone(data)
    data.update(exact3=os.environ["EXACT3_PIN"], rustc=g.run(["rustc","--version"], "rustc").strip())
    assert data["rustc"].split()[1] == os.environ["RUSTUP_TOOLCHAIN"]
    data["rung2"] = coverage()
    present(data)
    os.chdir(here)
    data["model"] = model.run(g, here)
    data["idle"] = idle.run(g)
    data["portable_overlay"] = integrate.run(g)
    data["wasm"] = faults.wasm(g, data["model"]["replay"])
    data["row_mutations"] = faults.campaign(g)
    # Cargo hashes the scratch directory into the test executable path.
    # Keep the target name and arguments, just as group.run keeps $S.
    for step in g.commands:
        step["command"] = re.sub(r"(?<=[/-])[0-9a-f]{16}(?=/| |$)", "$BUILD_ID", step["command"])
    data["commands"] = g.commands
    (g.S / "evidence.json").write_text(json.dumps(data, indent=2)+"\n")


if __name__ == "__main__":
    main()
