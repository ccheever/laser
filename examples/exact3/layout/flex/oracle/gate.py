"""Regenerate from the pin. Only successful runs justify coverage."""
import csv
import hashlib
import json
import lzma
import os
import platform
from pathlib import Path
from workspace import FLEX, HERE, LASER, OUT, ROOT, RUST, harvest, run, rust_flags, suite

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


def tests(data):
    assert len(data) % 48 == 0
    funcs = []
    for i in range(0, len(data), 48*128):
        chunk = data[i:i+48*128]
        literal = "".join(f"\\x{x:02x}" for x in chunk)
        funcs.append(f'fn test_fx_axis_{i}() -> u32:\n\tfacets no_gc, fuel\n\treturn fx_replay_axes(data: b"{literal}", count: {len(chunk)//48})\n')
    return "\n".join(funcs)


def replay(data):
    code = source()
    harness = Path("oracle/replay.lsrk").read_text()
    (OUT / "replay.lsrk").write_text(code + "\n" + harness + "\n" + tests(data))
    result = run(LASER, "test", "replay.lsrk", "--target=native64", "--json", log="replay.json")
    summary = json.loads(result.stdout)
    assert summary["ok"] and summary["passed"] == (len(data)//48+127)//128
    assert summary["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
    print(summary)
    seed = "if reverse: return free-%fx_prefix"
    assert code.count(seed) == 1
    mutated = code.replace(seed, "if not reverse: return free-%fx_prefix")
    (OUT / "seed.lsrk").write_text(mutated + "\n" + harness + "\n" + tests(data[:48*128]))
    result = run(LASER, "test", "seed.lsrk", "--target=native64", "--json", log="seed.json", success=False)
    assert result.returncode != 0 and json.loads(result.stdout)["failed"] == 1
    return dict(arms=summary["arms"], tests=summary["passed"], vectors=len(data)//48, sha256=sha(data), refused=["reverse"])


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
                                 "laser test seed.lsrk --target=native64 --json"], **replay(data))
    e["rung3"] = dict(commands=[], passed=0)
    e["ok"] = True


if __name__ == "__main__":
    e = dict(rust_pin=PIN, compiler_pin=(Path(os.environ["KPORT"]) / "compiler-pin").read_text().strip(),
             host=platform.platform(), rustc=run("rustc", "--version", cwd=RUST).stdout.strip(), ok=False)
    try:
        gate(e)
    finally:
        Path("evidence.json").write_text(json.dumps(e, indent=2) + "\n")
