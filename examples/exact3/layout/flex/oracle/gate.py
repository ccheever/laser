"""Regenerate from the pin. Only successful runs justify coverage."""
import csv
import hashlib
import json
import lzma
import os
import platform
from pathlib import Path
from workspace import FLEX, HERE, LASER, OUT, ROOT, RUST, harvest, run, rust_flags, suite

from review import axes_blocks, mutate_axes, test, wasm
from adapter.integrate import integrated

SOURCES = ["core/alignment.lsrk"]
PIN = "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def scope():
    files = {str(p.relative_to(RUST)) for p in FLEX.rglob("*.rs")}
    with open("coverage.csv") as f:
        rows = list(csv.DictReader(f))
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
    return "\n".join(Path(p).read_text() for p in SOURCES)


def answers():
    run("rustc", *rust_flags(), HERE / "oracle/answers.rs", "-o", OUT / "answers", cwd=RUST)
    run(OUT / "answers")
    return (OUT / "axes.bin").read_bytes()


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
    print("Lean", report)
    return report


def replay(data):
    code = source() + "\n" + Path("oracle/replay.lsrk").read_text()
    summary = test(code, axes_blocks(data), "replay")
    counts = {"axes": len(data)//48}
    wasm(code, counts)
    return dict(arms=summary["arms"], tests=summary["passed"], vectors=counts,
                sha256=sha(data), refused=mutate_axes(code, data))


def gate(e):
    e["rust_files_sha256"] = scope()
    e["source"] = dict(paths=SOURCES, sha256=sha(source().encode()))
    e["rung1"] = dict(commands=["laser verify flex.lsrk --target=<target> --lean --json",
                                  "laser build flex.lsrk --target=<target> --release --lean --json"],
                       targets=verify())
    e["stock"] = suite(RUST)
    e["observed"] = harvest()
    assert e["observed"]["passed"] == e["stock"]["passed"] and e["stock"]["ignored"] == 0
    data = answers()
    assert data == lzma.decompress(Path("oracle/axes.xz").read_bytes()), "changed oracle answers"
    e["rung2"] = dict(commands=["cargo build --offline --locked --release -p exact-layout-flex --message-format=json",
                                 "rustc --edition=2021 -Clto=thin -Copt-level=3 -Cpanic=abort -Ccodegen-units=1 oracle/answers.rs with Cargo artifacts",
                                 "./answers", "laser test replay.lsrk --target=native64 --json",
                                 "laser build probe.lsrk --target=wasm32 --release --lean and node oracle/wasm.mjs",
                                 "laser test axis_seed_N.lsrk --target=native64 --json"], **replay(data))
    e["rung3"] = dict(scope=SOURCES, suites=integrated())
    assert e["rung3"]["suites"][0]["passed"] == e["stock"]["passed"]
    e["ok"] = True


if __name__ == "__main__":
    e = dict(rust_pin=PIN, compiler_pin=(Path(os.environ["KPORT"]) / "compiler-pin").read_text().strip(),
             host=platform.platform(), rustc=run("rustc", "--version", cwd=RUST).stdout.strip(), ok=False)
    try:
        gate(e)
    finally:
        Path("evidence.json").write_text(json.dumps(e, indent=2) + "\n")
