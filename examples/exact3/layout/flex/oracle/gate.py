"""Regenerate from the pin. Only successful runs justify coverage."""
import csv
import hashlib
import json
import lzma
import os
import platform
import sys
from pathlib import Path
from workspace import FLEX, HERE, LASER, OUT, RUST, harvest, run, rust_flags, suite

from review import axes_blocks, line_blocks, weight_blocks, mutate_axes, mutate_rounds, test, wasm
from adapter.integrate import integrated
import geo_gate
from link import coverage, link

SOURCES = ["vendor/base/libm/integral.lsrk", "shared.lsrk", "core/alignment.lsrk", "core/distribution.lsrk"]
PIN = "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def scope():
    files = {str(p.relative_to(RUST)) for p in FLEX.rglob("*.rs")}
    rows = coverage()
    assert len(rows) == len(files) == 22 and {r["rust_path"] for r in rows} == files
    digest = hashlib.sha256()
    for row in rows:
        path = row["rust_path"]
        data = (RUST / path).read_bytes()
        assert int(row["rust_lines"]) == len(data.split(b"\n")), path
        digest.update(path.encode() + b"\0" + data)
        assert all(Path(f).is_file() for f in row["k_paths"].split())
    assert sha(Path("shared.lsrk").read_bytes()) in Path("PLAN.md").read_text()
    return digest.hexdigest()


def source():
    return "\n".join(line for p in SOURCES for line in Path(p).read_text().splitlines()
                     if not line.startswith('from "')) + "\n"


def answers():
    data = (FLEX / "src/distribution.rs").read_text()
    (OUT / "stock.rs").write_text(data.replace("//!", "//", 1))
    args = ["cargo", "build", "--release", "--offline", "--locked", "-p", "libm@0.2.16", "--message-format=json"]
    artifacts = run(*args, cwd=RUST, log="libm.log").stdout.splitlines()
    [libm] = [name for row in artifacts if row.startswith("{")
              for name in json.loads(row).get("filenames", []) if name.endswith(".rlib") and Path(name).name.startswith("liblibm")]
    flags = [*rust_flags(), f"--extern=libm={libm}"]
    result = {}
    for mode in ("platform", "libm"):
        cfg = ["--cfg", "exact_core_no_std"] if mode == "libm" else []
        run("rustc", *flags, *cfg, HERE / "oracle/answers.rs", "-o", OUT / "answers", cwd=RUST)
        bins = run(OUT / "answers").stdout.splitlines()
        rows = {name: (OUT / (name + ".bin")).read_bytes() for name in ("axes","weights","lines","integral")}
        if result:
            assert rows == result
        result = rows
    platform_ulp = {"round": {}, "trunc": {}}
    for row in bins:
        name, ulp, n = row.split()
        platform_ulp[name][ulp] = int(n)
    n = len(result["integral"]) // 24
    assert n and all(sum(counts.values()) == n for counts in platform_ulp.values())
    print("platform ULP histograms vs libm", platform_ulp)
    return result, dict(command=" ".join(args), input_count=n, platform=platform.platform(),
                        platform_ulp=platform_ulp, original_answers_identical=True,
                        reference="oracle/answers.rs with --cfg exact_core_no_std and --extern libm")


def integral(buf):
    from review import block
    code = Path("vendor/base/libm/integral.lsrk").read_text() + "\n" + Path("oracle/integral.lsrk").read_text()
    cases = [block(i, "integral", buf[i:i+6144], len(buf[i:i+6144])//24) for i in range(0, len(buf), 6144)]
    res = test(code, cases, "integral")
    wasm(code, {"integral":len(buf)//24})
    return dict(tests=res["passed"], arms=res["arms"], wasm=True,
                commands=["laser test integral.lsrk --target=native64 --json",
                          "laser build probe.lsrk --target=wasm32 --release --lean and node oracle/wasm.mjs integral=N"])


def verify():
    report = {}
    (OUT / "flex.lsrk").write_text(source())
    for target in ["native64", "wasm32"]:
        args = ["flex.lsrk", "--target=" + target, "--lean", "--json"]
        data = json.loads(run(LASER, "verify", *args, log=target + "-verify.json").stdout)
        assert data["ok"] and data["lean_certify_ok"]
        total = data["lean_total_sites"]
        approved = data["lean_approved_sites"]
        report[target] = dict(approved=approved, residual=total-approved, total=total)
        flags = ["--emit-abi", "."] if target == "native64" else []
        build = json.loads(run(LASER, "build", *args, "--release", *flags,
                               log=target + "-build.json").stdout)
        assert build["ok"]
    # A mutable row slice requires its element record in this module.
    # Partition the frozen declarations without creating a second type.
    # schema.probe separately imports every record including FxTarget.
    schema = Path("shared.lsrk").read_text()
    start = schema.index("pub record FxTarget:")
    end = schema.index("\n\n", start)
    (OUT / "shared.lsrk").write_text(schema[:start] + schema[end:])
    dist = Path("core/distribution.lsrk").read_text()
    imports, body = dist.split("\n", 1)
    assert imports.count("FxTarget, ") == 1
    dist = imports.replace("FxTarget, ", "") + "\n\n" + schema[start:end] + "\n" + body
    (OUT / "distribution.lsrk").write_text(dist + "\n" + Path(SOURCES[0]).read_text())
    native = json.loads(run(LASER, "build", "distribution.lsrk", "--release", "--lean",
                            "--emit-abi", "imports", "--json", log="imports.json").stdout)
    assert native["ok"] and native["modules"] == 2
    report["native_imports"] = dict(approved=native["lean_approved"], total=native["lean_total"],
                                    residual=native["lean_total"]-native["lean_approved"])
    print("Lean", report)
    return report


def replay(data):
    code = source()
    axis = code + Path("oracle/replay.lsrk").read_text()
    rounds = code + Path("oracle/rounds.lsrk").read_text()
    tests = [test(axis, axes_blocks(data["axes"]), "axes"),
             test(rounds, weight_blocks(data["weights"]), "weights"),
             test(rounds, line_blocks(data["lines"]), "lines")]
    run("clang", "-O3", "-std=c11", "-ffp-contract=off", "-c", "flex.c", "-o", "batch.o")
    run("rustc", *rust_flags(), f"-Clink-arg={OUT / 'batch.o'}", HERE / "oracle/batch.rs",
        "-o", OUT / "batch", cwd=RUST)
    batch = json.loads(run(OUT / "batch").stdout)
    print("native batch", batch)
    counts = {"axes": len(data["axes"])//48, "weights": len(data["weights"])//40,
              "lines": batch["lines"]}
    wasm(axis + "\n" + Path("oracle/rounds.lsrk").read_text(), counts)
    rejected = mutate_axes(axis, data["axes"])
    contracts, rounds_rejected = mutate_rounds(code, counts)
    rejected.extend(contracts)
    print("refused", len(rejected), "alignment and", len(rounds_rejected), "distribution mutations")
    return dict(arms=tests[0]["arms"], tests=sum(t["passed"] for t in tests), vectors=counts,
                sha256={name:sha(buf) for name,buf in data.items()}, batch=batch,
                refused=dict(alignment=rejected, distribution=rounds_rejected))


def gate(e):
    combined = link(checks=True)
    encoded = json.dumps(combined, indent=2) + "\n"
    Path("vendor/link.json").write_text(encoded)
    e["combined"] = dict(command="./check.sh", report="vendor/link.json", sha256=sha(encoded.encode()),
                         checks=combined["checks"], targets={key: entry["symbols"] for key, entry in combined["targets"].items()},
                         schema=combined["imports"]["passed"], projections=combined["projections"]["passed"])
    e["rust_files_sha256"] = scope()
    e["source"] = dict(paths=SOURCES, sha256=sha(source().encode()))
    e["rung1"] = dict(commands=["laser build distribution.lsrk --release --lean --emit-abi imports --json",
                                  "laser verify flex.lsrk --target=<target> --lean --json",
                                  "laser build flex.lsrk --target=<target> --release --lean --json"],
                       targets=verify())
    e["rung1"]["geometry_library"] = geo_gate.library()
    e["stock"] = suite(RUST)
    e["observed"] = harvest()
    assert e["observed"]["passed"] == e["stock"]["passed"] and e["stock"]["ignored"] == 0
    data, math = answers()
    for name, buf in data.items():
        assert buf == lzma.decompress(Path("oracle", name + ".xz").read_bytes()), name
    e["rung2"] = dict(commands=["cargo build --offline --locked --release -p exact-layout-flex --message-format=json",
                                 "rustc --edition=2021 -Clto=thin -Copt-level=3 -Cpanic=abort -Ccodegen-units=1 oracle/answers.rs with Cargo artifacts",
                                 "./answers", "laser test <axes|weights|lines>.lsrk --target=native64 --json",
                                 "clang -O3 -std=c11 -ffp-contract=off -c flex.c -o batch.o",
                                 "rustc with Cargo artifacts and batch.o oracle/batch.rs && ./batch",
                                 "laser build offer.lsrk --target=wasm32 --release --lean and node oracle/offers.mjs",
                                 "rebuild each distribution mutation with --target=wasm32 --release --lean and replay",
                                 "laser build probe.lsrk --target=wasm32 --release --lean and node oracle/wasm.mjs",
                                 "laser test axis_seed_N.lsrk --target=native64 --json",
                                 "rebuild two weakened alignment contracts and eight direct guards for oracle/offers.mjs"], **replay(data))
    e["rung2"]["libm"] = dict(**math, **integral(data["integral"]))
    e["rung2"]["geometry"] = geo_gate.differential()
    geometry = e["rung2"]["geometry"]
    assert geometry["observation"]["passed"] == e["stock"]["passed"] + geometry["supplemental"]
    assert geometry["observation"]["ignored"] == 0
    e["rung3"] = dict(scope=SOURCES + ["core/geometry.lsrk", "core/lengths.lsrk", "core/metrics.lsrk"],
                      suites=integrated())
    e["rung3"]["adapter"] = "oracle/adapter/integrate.py using clang -O3 -ffp-contract=off and llvm-ar for native and wasm32"
    release, debug, dependent = e["rung3"]["suites"]
    assert release["passed"] == e["stock"]["passed"] == 67 and debug["passed"] == 68
    assert release["ignored"] == debug["ignored"] == 0
    assert dependent["passed"] >= 155 and dependent["ignored"] <= 20
    e["ok"] = True


if __name__ == "__main__":
    if sys.argv[1:] == ["build"]:
        verify()
        geo_gate.library()
        sys.exit(0)
    compiler = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    e = dict(rust_pin=PIN, compiler_pin=compiler, compiler_sha256=sha(Path(LASER).read_bytes()),
             host=platform.platform(), rustc=run("rustc", "--version", cwd=RUST).stdout.strip(), ok=False)
    try:
        gate(e)
    finally:
        Path("evidence.json").write_text(json.dumps(e, indent=2) + "\n")
