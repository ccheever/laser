"""Summarize fresh check.sh logs. Fail closed on missing cases, targets or counts."""
from results import parity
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
expected = re.findall(r"#\[test\]\s+fn (\w+)\(", (host/"oracle/adapter/probes.rs").read_text())
assert probes == cargo("integrated-probes.log") and probes
assert sorted(expected) == sorted(name for _, name, status in probes if status == "ok")
constants = Path("stock-constants.log").read_text().splitlines()
assert constants and constants == Path("integrated-constants.log").read_text().splitlines()
names = {name for file in (rust/"game/host/src").glob("*.rs")
         for name in re.findall(r"^pub const (\w+):", file.read_text(), re.M)}
assert names == {line.split("=")[0] for line in constants}
entries = Path("skipped-entries").read_text().splitlines()
skips, substitutions = entries[::2], entries[1::2]
assert skips and all(s.startswith("refused skip gh_") for s in skips)
assert substitutions == [s.replace("refused skip ", "refused substitution ") for s in skips]
audit = Path("integrated-mutations").read_text().splitlines()
required = re.findall(r'^    \("(\w+)",', (host/"oracle/adapter/mutations.py").read_text(), re.M)
assert required and audit == ["refused integrated " + n for n in required]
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
assert diff[-1].startswith("diff 100000 ")
generated, restored, malformed = map(int, matches("diff.log",
    r"generated (\d+) each origin readback admit restore snapshot write_str write, (\d+) valid restores, (\d+) invalid UTF-8 checks"))
assert generated >= 1_000_000 and 0 < restored < generated and malformed > 0
assert all(any(tag in line for line in diff) for tag in
           ("interval fixtures", "geometry", "special float inputs", "queue traces", "record attempts"))
rows = list(csv.DictReader((host / "coverage.csv").open()))
assert {row["rust_path"] for row in rows} == {
    str(p.relative_to(rust)) for p in (rust / "game/host").rglob("*.rs")}
for row in rows:
    assert (rust / row["rust_path"]).read_bytes().count(b"\n") == int(row["rust_lines"])
    assert all((host / p).is_file() for p in row["k_paths"].split())
    assert int(row["rung"]) <= 3 and (row["status"] == "untouched") == (row["rung"] == "0")

# Dependency controls run live. Identify the exact public client, generated
# binding inputs, Rust originals, fault definitions and compiler pins used.
dependencies = [host/"check.sh", host/"oracle/link.py", host/"oracle/workspace.py",
                *sorted((host/"oracle/adapter").glob("*.*")),
                *sorted((rust/"game/host/src").glob("*.rs")),
                Path("api.lsrk"), Path("kapi/api.rs"), Path("integrated-rustc")]
hashes = [hashlib.sha256(p.read_bytes()).hexdigest() for p in dependencies]
integration_key = hashlib.sha256(json.dumps(
    [pin("compiler"), pin("exact3"), hashes, Path("seed-key").read_text()]).encode()).hexdigest()
data = {
    "crate": "exact-game-host",
    "compiler_pin": pin("compiler"),
    "base_snapshot": Path("base-snapshot").read_text().strip(),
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
                         "laser test vectors.lsrk --target=native64 --json", "laser test host.lsrk --target=native64 --json",
                         "cmp oracle/embedded.lsrk embedded.lsrk",
                         "laser build stack.lsrk --lean --target=wasm32 --release --wasm-export laser_gh_stack -o stack.wasm",
                         "node oracle/stack.mjs", f"node oracle/run.mjs {wasm*2}", "./diff", "python3 oracle/proofs.py verify", "python3 -u oracle/proofs.py seeds"],
            "rust_cases": len(cases), "fixture_calls": fixture, "added_calls": extra,
            "unique_scripts": unique, "operations_after_coalescing": int(ops), "sha256": digest,
            "three_arm": {"replay_groups": vectors-base, "direct": direct-base, "base_shared": base},
            "wasm_passed": wasm, "default_stack_queue_passed": 1, "native_differential": diff[:-1] + [diff[-1].rsplit(" ", 1)[0]],
            "generated_iterations": generated, "valid_restores": restored, "invalid_utf8_checks": malformed,
            "mutation_inputs_sha256": Path("seed-key").read_text(), "mutations_refused": len(mutants), "mutations": mutants
        },
        "3": {
            "commands": ["source oracle/adapter/run.sh",
                         "cargo build --offline --locked --release -p exact-game-host --message-format=json",
                         *[f"cargo test --offline --locked -p exact-game-{member}{mode}"
                           for member in ("host", "mount") for mode in ("", " --release")],
                         "./stock-constants", "./integrated-constants", "cmp stock-constants.log integrated-constants.log",
                         "./stock-probes", "./integrated-probes", "python3 -u oracle/adapter/mutations.py",
                         "python3 -u oracle/adapter/skips.py"],
            "library": "libapi.a from rung 1",
            "profiles_identical": True,
            "additional_probes_passed_per_build": len(probes),
            "additional_probes": [name for _, name, _ in probes],
            "public_constants_compared": len(constants), "constants": constants,
            "integration_inputs_sha256": integration_key,
            "runtime_entries": len(skips),
            "substitutions_refused": len(substitutions), "substitutions": substitutions,
            "skipped_calls_refused": len(skips), "skipped_calls": skips,
            "integrated_mutations_refused": len(audit),
            "integrated_mutations": audit,
            "stock_and_integrated_identical_test_names_and_outcomes": counts,
            "unchanged": ["host/tests", "host/src/anchors.rs tests", "host/src/scale.rs tests", "mount"],
            "scope": "Runtime calls plus compile-time constants. Platform traits, GPU reexports and world dispatch stay Rust."
        }
    }
}
(host / "evidence.json").write_text(json.dumps(data, indent=2) + "\n")
print(data["coverage"], counts)
