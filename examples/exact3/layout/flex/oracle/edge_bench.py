"""Time the unmodified 577-line example end to end, with a duplicate control."""
import csv
import json
import os
from pathlib import Path
import shutil
import statistics
import sys
import time
from adapter.integrate import prepare
from workspace import FLEX, HERE, OUT, RUST, mirror, run


def build(work, env):
    data = run("cargo", "build", "--jobs", "1", "--release", "--offline", "--locked", "-p",
               "exact-layout-flex", "--example", "share_edges", "--message-format=json",
               cwd=work, env=env)
    results = [json.loads(x) for x in data.stdout.splitlines() if x.startswith("{")]
    [exe] = [r["executable"] for r in results if r.get("executable") and
             r["target"]["name"] == "share_edges"]
    return exe


def sample(path):
    start = time.monotonic_ns()
    pid = os.posix_spawn(path, [path], os.environ)
    got, status, usage = os.wait4(pid, 0)
    elapsed = time.monotonic_ns() - start
    assert got == pid and status == 0
    return elapsed, usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)


def matched_build(work, env):
    # Reuse the adapter but link a records-only rlib. No generated functions
    # and no K object are available to this timing control.
    root = mirror("matched")
    src = root / "layout/flex/src"
    dest = src / "control"
    dest.mkdir(exist_ok=True)
    for name in ("quotient", "compact"):
        shutil.copyfile(HERE / f"oracle/{name}.rs", dest / f"{name}.rs")
    shutil.copyfile(HERE / "oracle/control.rs", src / "control.rs")
    shutil.copyfile(FLEX / "src/alignment.rs", dest / "alignment.rs")
    shutil.copyfile(FLEX / "src/distribution.rs", dest / "stock.rs")
    tags = (HERE / "oracle/packing.rs").read_text().replace("crate::alignment", "super::alignment")
    (dest / "packing.rs").write_text(tags)
    with (src / "lib.rs").open("a") as f:
        f.write("\nmod control;\n")
    for name in ("alignment", "distribution", "layout"):
        data = (work / f"layout/flex/src/{name}.rs").read_text()
        (src / f"{name}.rs").write_text(data.replace("use flex_k as k;", "use crate::control as k;"))
    records, functions = (OUT / "flex.rs").read_text().split('unsafe extern "C" {', 1)
    assert "laser_fx_" in functions and "laser_fx_" not in records
    folder = OUT / "matched-native"
    folder.mkdir(exist_ok=True)
    (folder / "records.rs").write_text(records[records.index("#[repr(C)]"):])
    lib = folder / "libflex_k.rlib"
    run("rustc", "--edition=2021", "--crate-type=rlib", "--crate-name=flex_k", "-Copt-level=3",
        folder / "records.rs", "-o", lib, cwd=RUST)
    [key] = [key for key in env if key.endswith("_RUSTFLAGS") and "WASM32" not in key]
    return build(root, {key: f"-Ldependency={folder} --extern=flex_k={lib}", "CARGO_TARGET_DIR": str(OUT / "target-matched")})


def compare():
    stock = build(RUST, {})
    work, env = prepare("edge")
    env["CARGO_TARGET_DIR"] = str(OUT / "target-edge")
    k = build(work, env)
    matched = matched_build(work, env)
    assert len({stock, k, matched}) == 3
    print("example image bytes stock, matched, K", *(Path(p).stat().st_size for p in (stock, matched, k)))
    paths = (stock, stock, matched, k)
    arms = ("rust", "control", "matched", "k")
    columns = ["pair"] + [a + s for s in ("_ns", "_peak") for a in arms]
    samples = []
    for i in range(-4, 20):
        values = [None]*4
        for j in range(4):
            arm = (j+i) % 4
            values[arm] = sample(paths[arm])
        if i >= 0:
            samples.append([i, *[x[0] for x in values], *[x[1] for x in values]])
    with (OUT / "edges.csv").open("w") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(columns)
        writer.writerows(samples)
    print((OUT / "edges.csv").read_text())
    print("median", {col: statistics.median(row[j] for row in samples)
                     for j, col in enumerate(columns) if j})
    for a, b in [(2, 1), (4, 1), (4, 3)]:
        delta = sorted(100*(row[a]/row[b]-1) for row in samples)
        print(columns[a], "vs", columns[b], "paired changes", delta[5], statistics.median(delta), delta[14])
