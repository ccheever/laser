"""Publish a single run only after matching the two suites and both pins."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess

group = Path(__file__).resolve().parents[1]


def pin(file, name):
    value = Path(file).read_text().strip()
    if "KPORT" in os.environ and (Path(os.environ["KPORT"]) / file).exists():
        assert value == (Path(os.environ["KPORT"]) / file).read_text().strip()
    assert value == os.environ.get(name, value)
    return value


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def lean(name):
    prefix = "" if name == "walk" else name + "."
    native = Path(prefix + "native.log").read_text()
    approved, total, residual = map(int, re.search(
        r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual", native).groups())
    assert approved + residual == total
    assert f"{approved}/{total} sites Lean-certified" in Path(prefix + "verify.log").read_text()
    assert f"LEAN {approved}/{total}" in Path(prefix + "wasm.log").read_text()
    return dict(approved=approved, residual=residual, total=total,
                sha256=digest(name + ".lsrk"), wasm_bytes=Path(name + ".wasm").stat().st_size)


def numbers(file):
    return {k: int(v) for k, v in re.findall(r"(\w+) (\d+)", Path(file).read_text())}


def numbers_line(file, prefix):
    line, = [l for l in Path(file).read_text().splitlines() if l.startswith(prefix)]
    words = line.split()
    out = {"digest": words[-1]}
    out.update((k, int(v)) for k, v in zip(["files", "map_entries", "margin_values", "files_with_writes"],
                                            [words[2], words[5], words[8], words[12]]))
    return out


def tests(file):
    log = Path(file).read_text()
    passed = sum(map(int, re.findall(r"test result: ok\. (\d+) passed", log)))
    cases = Counter(re.findall(r"^test (.+?) \.\.\. ok$", log, re.M))
    assert passed == sum(cases.values()) and passed > 0
    return cases


def refused(file):
    names = re.findall(r"^rejected (\w+)", Path(file).read_text(), re.M)
    assert names and len(names) == len(set(names))
    return dict(count=len(names), names=names)


harvest = tests("capture/harvest.log")
integrated = tests("integrated.log")
assert not (harvest - integrated)
audit = Counter({k: v for k, v in integrated.items() if k.startswith("spans::walk_audit::")})
stock_audit = tests("stock-audit.log")
assert audit and stock_audit == audit, (audit, stock_audit)
dependent = integrated - harvest - audit
assert dependent and "allowlist_regressions.rs" in Path("integrated.log").read_text()
root = Path(os.environ["RUST_TREE"])
walk = Path("contract/syntax/src/walk.rs")
stock = (root/walk).read_bytes()
assert (Path("work")/walk).read_bytes().endswith(stock[stock.index(b"#[cfg(test)]"):])
for crate in ("syntax", "validate"):
    for test in (root/"contract"/crate/"tests").rglob("*"):
        if test.is_file():
            assert test.read_bytes() == (Path("work") / test.relative_to(root)).read_bytes()
parity = Path("parity.log").read_text()
passed, total = map(int, re.search(r"(\d+)/(\d+) passed", parity).groups())
assert passed == total == Path("cases.lsrk").read_text().count("pub fn test_cs_")
assert "Native -O3 == ASan/UBSan == Pilot" in parity
vectors = {}
for name in ["binds.txt", "vectors.txt", "locations.txt"]:
    assert digest(name) == digest(group/"oracle"/name)
    vectors[name] = dict(lines=len(Path(name).read_text().splitlines()), sha256=digest(name))
capture = numbers("capture/capture.log")
corpus = numbers("corpus.log")
assert capture["unique"] == corpus["inputs"] > 0
cmds = []
for script in ["check.sh", "oracle/aggregate.sh"]:
    for line in (group/script).read_text().splitlines():
        if line.startswith('"$LASER" ') and " test " not in line:
            cmds.append(line.split(" >")[0].replace('"$LASER"', "laser"))
report = dict(
    host=platform.platform(),
    rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
    scope="walk", compiler_sha256=digest(os.environ["LASER"]),
    compiler_pin=pin("compiler-pin", "K_PIN"),
    exact3_pin=pin("exact3-pin", "EXACT3_PIN"),
    reproduce="./check.sh",
    rung1=dict(commands=cmds, walk=lean("walk"), joined=lean("joined"),
               join="python3 -B ../oracle/join.py <scratch> lex tree members walk"),
    rung2=dict(
        commands=[
            "cargo build --offline --locked --release -p contract-syntax --message-format=json",
            "./driver vectors", "./driver locations", "./driver binds",
            "node oracle/wasm.js", "laser test cases.lsrk", "python3 -B oracle/seeds.py",
            "cargo test --offline --locked -p contract-syntax (boundary capture)",
            "./driver corpus", "./driver probe (reference)",
        ],
        frozen=vectors, three_arm=passed, output=parity.strip(),
        wasm=numbers("wasm.result"), mutations=refused("seeds.log"),
        capture=capture, native_corpus=corpus, spelling=numbers("spellings.log")),
    rung3=dict(
        commands=[
            "python3 -B oracle/adapter/install.py", "python3 -B oracle/adapter/bypass.py inject",
            "cargo test --offline --locked -p contract-syntax -p contract-validate",
            "cargo build --offline --locked -p contract-syntax --example walk_probe --message-format=json",
            "python3 -B oracle/adapter/bypass.py compare",
        ],
        replaced=["contract/syntax/src/spans.rs", str(walk)],
        syntax=sum(harvest.values()), validate=sum(dependent.values()),
        adapter_in_crate_tests=dict(stock=sum(stock_audit.values()), ported=sum(audit.values())),
        dependent_tests=sorted(dependent), skipped_calls_refused=refused("bypass.log"),
        matched_panics=re.findall(r"^matched panic (\w+)", Path("bypass.log").read_text(), re.M),
        harvested_visit=numbers_line("bypass.log", "harvested files ")))
assert set(report["rung3"]["matched_panics"]) == {"front", "back"}
report["rungs"] = {str(i): report.pop("rung" + str(i)) for i in range(1, 4)}
report["reference_lines"] = {name: len((root/name).read_bytes().splitlines())
                             for name in report["rungs"]["3"]["replaced"]}
Path("evidence.json").write_text(json.dumps(report, indent=2) + "\n")
print("Evidence", Path.cwd() / "evidence.json")
