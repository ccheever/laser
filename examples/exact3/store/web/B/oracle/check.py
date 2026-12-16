"""Rebuild group B in the lead's join order, without reading root evidence."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess as sp
import sys

from integrate import comparison, integrated
from controls import controls
from seeds import seeded, sweep

base = Path.cwd()
d = Path(os.environ["TMPDIR"]).resolve()
k_only = sys.argv[1:] in (["k-only"], ["sweep"])
tree = None if k_only else Path(os.environ["RUST_TREE"]).resolve()
rust = None if k_only else tree / "store/web"
laser = os.environ["LASER"]
env = dict(os.environ)
version = sp.check_output([laser, "--version"], text=True).strip()
pin = re.search(r"\bgit=([0-9a-f]{40})\b", version)[1]
assert pin == env["K_PIN"], (pin, env["K_PIN"])
proof = dict(compiler_pin=pin, compiler_version=version, host=platform.platform(),
             rung1={"commands": []}, rung2={"commands": []}, rung3={"commands": []})
if not k_only:
    rustc = sp.check_output(["rustc", "--version"], text=True).strip()
    toolchain = (tree / "rust-toolchain.toml").read_text()
    assert rustc.split()[1] == re.search(r'channel\s*=\s*"([^"]+)"', toolchain)[1]
    proof.update(rustc=rustc, rust_pin=env["EXACT3_PIN"])
providers = "vendor/api/utf8 vendor/api/bytes vendor/api/api vendor/api/batch vendor/files/utf8 vendor/files/files types A/crc A/eight A/format A/header A/manifest A/layout A/slot A/heads A/work".split()
files = [Path("..", name + ".lsrk") for name in providers] + [Path("rows.lsrk"), Path("order.lsrk")]
code = "\n".join(f.read_text() for f in files)
proof["sha256"] = hashlib.sha256(code.encode()).hexdigest()
src = d / "rows.lsrk"
src.write_text(code)


def run(rung, *args, cwd=base):
    cmd = shlex.join(list(map(str, args))).replace(laser, "$LASER").replace(str(d), "$TMPDIR")
    if tree:
        cmd = cmd.replace(str(tree), "$RUST_TREE")
    cmd = cmd.replace(str(d.parent), "$CARGO_TARGET_DIR")
    if cwd != base:
        cmd = "cd " + str(cwd).replace(str(d), "$TMPDIR").replace(str(tree), "$RUST_TREE") + " && " + cmd
    if cmd not in proof[rung]["commands"]:
        proof[rung]["commands"].append(cmd)
    p = sp.run(args, cwd=cwd, env=env, text=True, capture_output=True)
    if p.returncode:
        raise RuntimeError(cmd + "\n" + p.stderr + p.stdout)
    return p.stdout


def harness():
    harness = d / "harness"
    shutil.copytree("oracle", harness, dirs_exist_ok=True)
    manifest = harness / "Cargo.toml"
    manifest.write_text(manifest.read_text().replace("RUST_TREE", str(tree)))
    (d / "source.rs").write_text(f'#[path="{rust}/src/rows.rs"] mod rows;\n')
    test = (rust / "tests/checks/rows.rs").read_text()
    (d / "random.rs").write_text(test[test.index("struct Random"):test.index("fn slice(")])
    env.update(ROW_SOURCE=str(d/"source.rs"), SW_ROWS=str(d/"random.rs"))
    law = (rust / "tests/checks/replay_law.rs").read_text()
    (d / "shape.rs").write_text(law[law.index("#[derive"):law.index("type Edits")])
    (d / "measure.rs").write_text(f'#[path="{rust}/tests/measure/mod.rs"] mod measure;\n')
    env.update(ROW_BINDINGS=str(d/"rows.rs"), ROW_SHAPE=str(d/"shape.rs"), ROW_MEASURE=str(d/"measure.rs"))
    return manifest


def build():
    run("rung1", laser, "build", src, "--target=native64", "--release", "--lean",
        "--emit-abi", d, "--static-lib", d/"librows.a")
    assert env["K_PIN"][:12] in (d/"rows.rs").read_text().splitlines()[0]


def bench():
    build()
    archive = hashlib.sha256((d/"librows.a").read_bytes()).hexdigest()
    run("rung1", "cargo", "rustc", "--offline", "--locked", "--release", "--manifest-path", harness(),
        "--bin", "rows-bench", "--", "-Cmetadata="+archive, "-Lnative="+str(d), "-lstatic=rows")
    print(run("rung1", d.parent/"release/rows-bench"), end="")


def oracle():
    manifest = harness()
    run("rung2", "cargo", "rustc", "--release", "--offline", "--locked", "--manifest-path", manifest, "--bin", "rows-vectors", "--", "--cfg", "test")
    return run("rung2", d.parent / "release/rows-vectors")


def generated():
    result = {}
    exe = d / "generated"
    for checks, debug in [("yes", "no"), ("no", "yes")]:
        cfg = ["--cfg", "checked_overflow"] if checks == "yes" else []
        run("rung3", "rustc", "--edition=2021", "--test", "-O", "oracle/adapter/generated.rs",
            "-Coverflow-checks="+checks, "-Cdebug-assertions="+debug, *cfg,
            "-Lnative="+str(d), "-lstatic=rows", "-o", exe)
        output = run("rung3", exe, "--nocapture", "--test-threads=1")
        n = int(re.search(r"compared (\d+) generations", output)[1])
        passed = re.findall(r"^test (\w+) \.\.\.", output, re.M)
        assert n >= 1_000_000 and set(passed) == {
            "generated", "refusals", "overflow_policy", "order_after_apply", "order_twice", "split_boundary", "varied_batches"}
        result[checks] = dict(generations=n, debug_assertions=debug, passed=passed)
        print("Overflow checks", checks, result[checks], flush=True)
    return result


def inventory():
    with Path("coverage.csv").open() as f:
        rows = list(csv.DictReader(f))
    group = next(row for row in csv.DictReader(Path("../GROUPS.tsv").read_text().splitlines(), delimiter="\t") if row["group"] == "B")
    assert [r["rust_path"] for r in rows] == group["paths"].split(",")
    for row in rows:
        path = tree / row["rust_path"]
        data = path.read_bytes()
        assert data.count(b"\n") == int(row["rust_lines"])
        row.update(rust_lines=int(row["rust_lines"]), rung=int(row["rung"]),
                   sha256=hashlib.sha256(data).hexdigest())
        assert row["status"] == ("replayed" if row["kind"] == "test" else "complete")
        assert all(Path(k).is_file() for k in row["k_paths"].split())
    return rows


def check():
    proof["group"] = "B"
    proof["sources"] = [str(f) for f in files]
    if not k_only:
        proof["rung3"].update(adapter="oracle/adapter/rows.rs", overlay="only store/web/src/rows.rs plus binding and link glue")
        proof["rows"] = inventory()
    build()
    for target in ["native64", "wasm32"]:
        v = json.loads(run("rung1", laser, "verify", src, "--lean", "--target="+target, "--json"))
        assert v["ok"] and v["lean_certify_ok"]
        n = v["lean_approved_sites"]
        proof["rung1"][target] = dict(approved=n, residual=v["lean_total_sites"]-n)
        print(target, proof["rung1"][target], flush=True)
    tests = d / "replay.lsrk"
    vectors = Path("oracle/vectors.lsrk").read_text()
    if not k_only:
        fresh = oracle()
        (d / "vectors.lsrk").write_text(fresh)
        assert fresh == vectors
    helpers = [Path(f"oracle/{part}.lsrk").read_text() for part in ["replay", "loans"]]
    tests.write_text("\n".join([code, *helpers, vectors]))
    report = json.loads(run("rung2", laser, "test", tests, "--json"))
    assert report["ok"] and report["passed"] == tests.read_text().count("pub fn test_sw_") > 0
    assert len(report["entries"]) == 1 and report["entries"][0]["status"] == "complete"
    entry = report["entries"][0]
    assert Path(entry["path"]) == tests and all(t["status"] == "passed" for t in entry["tests"])
    proof["rung2"].update(tests=report["passed"], arms=report["arms"])
    print("Laser", report["passed"], report["arms"], flush=True)
    assert set(report["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
    wasm = d / "replay.wasm"
    run("rung2", laser, "build", tests, "--target=wasm32", "--release", "--lean",
        "--wasm-ld-arg", "-zstack-size=1048576", "-o", wasm)
    passed = int(run("rung2", "node", "oracle/wasm.js", wasm))
    assert passed == report["passed"]
    proof["rung2"].update(wasm32_passed=passed, vectors=vectors.count("pub fn test_sw_"),
                          replay_sha256=hashlib.sha256(tests.read_bytes()).hexdigest())
    print("Wasm", passed, flush=True)
    if k_only:
        print("K-only replay from committed vectors", flush=True)
        return
    proof["rung3"]["overflow_checks"] = generated()
    proof["rung3"].update(integrated(tree, d, run, env))
    proof["rung2"]["history"] = comparison(tree, d, run, env)
    proof["rung3"].update(controls(d, run, env))
    proof["rung2"]["repeat_mutations"] = ["./check.sh sweep"]
    directed = seeded(d, files)
    proof["rung2"]["seeds_refused"] = directed["refused"]
    proof["rung2"]["directed_sha256"] = directed["sha256"]
    proof["rung2"]["kmutate"] = sweep(d, files)
    print("Refused", len(proof["rung2"]["seeds_refused"]), "directed seeds", flush=True)
    assert helpers == [Path(f"oracle/{part}.lsrk").read_text() for part in ["replay", "loans"]]
    assert vectors == Path("oracle/vectors.lsrk").read_text()
    assert src.read_text() == code == "\n".join(f.read_text() for f in files)
    output = d / "evidence.json"
    output.write_text(json.dumps(proof, indent=2) + "\n")
    print("Evidence", output)


if __name__ == "__main__":
    if sys.argv[1:] == ["bench"]:
        bench()
    elif sys.argv[1:] == ["sweep"]:
        print(sweep(d, files)["results"], flush=True)
        print("Refused", len(seeded(d, files)["refused"]), "directed seeds")
    elif not sys.argv[1:] or k_only:
        check()
    else:
        sys.exit("usage: ./check.sh [bench|sweep|k-only]")
