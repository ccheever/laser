"""Summarize fresh check.sh logs. Fail closed on missing cases, targets or counts."""
import collections
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re

host = Path(__file__).resolve().parents[1]
rust = Path(os.environ["RUST_TREE"])


def pin(name):
    if name == "compiler":
        supplied = os.environ.get("K_PIN") or os.environ.get("LASER_PIN")
        if supplied:
            return supplied
    key = name.upper() + "_PIN"
    if os.environ.get("KPORT"):
        path = Path(os.environ["KPORT"]) / (name + "-pin")
        if path.is_file():
            return path.read_text().strip()
    return os.environ.get(key, "unreported")


if Path("start-pin").exists():
    assert Path("start-pin").read_text().strip() == pin("compiler")


def matches(file, pattern):
    m = re.search(pattern, Path(file).read_text())
    assert m, (file, pattern)
    return m.groups()


def build(file):
    ok, total, left = map(int, matches(file, r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual"))
    assert ok + left == total
    return dict(approved=ok, total=total, residual=left)


def lean(target):
    a = json.loads(Path(target + ".json").read_text())
    assert a["ok"] and a["lean_certify_ok"] and a["verification_mode"] == "lean4"
    approved, total = a["lean_approved_sites"], a["lean_total_sites"]
    return dict(approved=approved, total=total, residual=total - approved)


def parity(name):
    passed, total = map(int, matches(name + ".log",
        rf"3-arm parity test {name}.lsrk: (\d+)/(\d+) passed \(Native -O3 == ASan/UBSan == Pilot\)"))
    assert passed == total
    return passed


def cargo(file):
    suite = "probe"
    results = []
    for line in Path(file).read_text().splitlines():
        if line.strip().startswith("Running "):
            suite = line.split(" (")[0].strip()
        match = re.match(r"test (.+?) \.\.\. (ok|ignored)", line)
        if match:
            results.append((suite, *match.groups()))
    assert results, file
    return sorted(results)


def cargo_suites(tree, mode):
    return {m: cargo(f"{tree}-{mode}-{m}.log") for m in ("host", "mount")}


profiles = (rust / "game/Cargo.toml").read_text().split("[profile.dev]", 1)[1]
for tree in ("integrated", "observed"):
    assert Path(tree, "Cargo.toml").read_text().endswith("[profile.dev]" + profiles)
    assert Path(tree, "rust-toolchain.toml").read_bytes() == (rust / "rust-toolchain.toml").read_bytes()
probes = cargo("stock-probes.log")
assert probes == cargo("integrated-probes.log") and len(probes) == 10
audit = Path("integrated-mutations").read_text().splitlines()
assert len(audit) == 9 and all(s.startswith("refused integrated ") for s in audit)
assert "Default Wasm stack compaction passed" in Path("stack.log").read_text()
cases = Path("cases.txt").read_text().splitlines()
counts = {}
for mode in ("debug", "release"):
    stock = cargo_suites("stock", mode)
    assert stock == cargo_suites("integrated", mode)
    assert all(stock[m] for m in ("host", "mount"))
    if mode == "debug":
        assert sorted(name.removesuffix(" - should panic") for _, name, status in stock["host"] if status == "ok") == cases
        assert stock["host"] == cargo("observed.log")
    counts[mode] = {m: {"passed": sum(status == "ok" for _, _, status in tests),
                         "ignored": [n for _, n, status in tests if status == "ignored"]}
                    for m, tests in stock.items()}

for name in ("anchors.rs", "scale.rs"):
    suffix = (rust / "game/host/src" / name).read_bytes().split(b"#[cfg(test)]", 1)[1]
    assert (Path("integrated/host/src") / name).read_bytes().endswith(b"#[cfg(test)]" + suffix)

vectors = parity("vectors")
direct = parity("host")
fixture, extra, unique = map(int, matches("answers.log",
    r"(\d+) fixture operations, (\d+) additional operations, (\d+) distinct scripts"))
ops, groups, digest = matches("pack.log", r"(\d+) operations after coalescing, (\d+) groups, sha256 (\w+)")
assert digest == hashlib.sha256(Path("answers").read_bytes()).hexdigest()
wasm = int(matches("wasm.log", r"(\d+) Wasm tests passed")[0])
base = (host / "vendor/base/text.lsrk").read_text().count("pub fn test_")
assert vectors == int(groups) + base and wasm == vectors + direct - base
mutants = Path("mutations").read_text().splitlines()
assert mutants and all(s.startswith("refused ") for s in mutants)
native = lean("native64")
assert native == build("native.log")
diff = Path("diff.log").read_text().splitlines()
assert len(diff) == 5 and diff[-1].startswith("diff 100000 ")
rows = list(csv.DictReader((host / "coverage.csv").open()))
assert {row["rust_path"] for row in rows} == {
    str(p.relative_to(rust)) for p in (rust / "game/host").rglob("*.rs")}
for row in rows:
    assert (rust / row["rust_path"]).read_bytes().count(b"\n") == int(row["rust_lines"])
    assert all((host / p).is_file() for p in row["k_paths"].split())
    assert int(row["rung"]) <= 3 and (row["status"] == "untouched") == (row["rung"] == "0")

data = {
    "crate": "exact-game-host",
    "compiler_pin": pin("compiler"),
    "exact3_pin": pin("exact3"),
    "host": {"os": platform.platform(), "machine": platform.machine(), "node": platform.node(),
             "rustc": Path("stock-rustc").read_text().strip(),
             "cargo": Path("stock-cargo").read_text().strip()},
    "rerun": "bash check.sh",
    "coverage": collections.Counter(row["status"] + "@" + row["rung"] for row in rows),
    "rungs": {
        "1": {
            "commands": [
                "laser verify suite.lsrk --target=native64 --lean --json",
                "laser verify suite.lsrk --target=wasm32 --lean --json",
                "laser build suite.lsrk --lean --target=native64 --release --emit-abi abi --static-lib libtests.a",
                "laser build suite.lsrk --lean --target=wasm32 --release --wasm-ld-arg -z --wasm-ld-arg stack-size=4194304 \"${exports[@]}\" -o host.wasm",
                "laser build api.lsrk --release --lean --target=native64 --emit-abi kapi --static-lib libapi.a",
                "laser build comparison.lsrk --lean --target=native64 --release --emit-abi compare --static-lib libhost.a"
            ],
            "lean_sites": {"suite_native64": native, "suite_wasm32": lean("wasm32"),
                           "api": build("apilog"), "comparison": build("compare.log")}
        },
        "2": {
            "commands": ["source oracle/harvest.sh", "source oracle/answer.sh", "./vectors", "cmp oracle/cases.txt cases.txt",
                         "gzip -dc oracle/vectors.gz | cmp - answers", "python3 oracle/pack.py",
                         "laser test vectors.lsrk --target=native64", "laser test host.lsrk --target=native64",
                         "cmp oracle/embedded.lsrk embedded.lsrk",
                         "laser build stack.lsrk --lean --target=wasm32 --release --wasm-export laser_gh_stack -o stack.wasm",
                         "node oracle/stack.mjs", f"node oracle/run.mjs {wasm*2}", "./diff", "python3 -u oracle/mutate.py"],
            "rust_cases": len(cases), "fixture_calls": fixture, "added_calls": extra,
            "unique_scripts": unique, "operations_after_coalescing": int(ops), "sha256": digest,
            "three_arm": {"replay_groups": vectors-base, "direct": direct-base, "base_shared": base},
            "wasm_passed": wasm, "default_stack_queue_passed": 1, "native_differential": diff[:-1] + [diff[-1].rsplit(" ", 1)[0]],
            "mutations_refused": len(mutants), "mutations": mutants
        },
        "3": {
            "commands": ["source oracle/adapter/run.sh",
                         "cargo build --offline --locked --release -p exact-game-host --message-format=json",
                         *[f"cargo test --offline --locked -p exact-game-{member}{mode}"
                           for member in ("host", "mount") for mode in ("", " --release")],
                         "./stock-probes", "./integrated-probes", "python3 -u oracle/adapter/mutations.py"],
            "library": "libapi.a from rung 1",
            "profiles_identical": True,
            "additional_probes_passed_per_build": len(probes),
            "additional_probes": [name for _, name, _ in probes],
            "integrated_mutations_refused": len(audit),
            "integrated_mutations": audit,
            "stock_and_integrated_identical_test_names_and_outcomes": counts,
            "unchanged": ["host/tests", "host/src/anchors.rs tests", "host/src/scale.rs tests", "mount"],
            "scope": "Runtime calls only. Platform traits, GPU reexports and world dispatch stay Rust."
        }
    }
}
(host / "evidence.json").write_text(json.dumps(data, indent=2) + "\n")
print(data["coverage"], counts)
