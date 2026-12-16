"""Write the receipt only after every requested gate has succeeded."""
import collections
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
from toolchain import verify

root = Path(os.environ["VIEWS"])


def verified(target):
    x = json.loads(Path(target + ".json").read_text())
    assert x["ok"] and x["lean_certify_ok"] and x["verification_mode"] == "lean4"
    approved = x["lean_approved_sites"]
    return dict(approved=approved, residual=x["lean_total_sites"] - approved)


def pin(name):
    p = Path(os.environ.get("KPORT", ".")) / (name + "-pin")
    if p.exists():
        return p.read_text().strip()
    return os.environ[name.upper() + "_PIN"]


def cargo(package):
    log = Path(package + ".log").read_text()
    results = re.findall(r"^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; "
                         r"0 measured; 0 filtered out;", log, re.M)
    assert results and len(results) == log.count("test result:") and "FAILED" not in log
    passed, ignored = (sum(map(int, col)) for col in zip(*results))
    assert passed > 0
    return dict(command="cargo test --offline --locked -p " + package,
                suites=len(results), passed=passed, ignored=ignored)


def case_counts():
    log = Path("exact-game-core.log").read_text()
    classes = ("sim::present_reset", "sim::present_transaction", "view::tests", "view::reframing_tests",
               "lens_validation", "render", "rig::taped", "rig::untaped",
               "rig_fixes::taped", "rig_fixes::untaped", "view_machine", "view_resize")
    result = {}
    for module in classes:
        cases = re.findall(r"^test " + module + r"::(.*) \.\.\. (.*)$", log, re.M)
        assert cases and all(end == "ok" for name, end in cases), module
        result[module] = len(cases)
    return result


vectors = Path("vectors").read_bytes()
assert vectors == (root / "oracle/vectors").read_bytes()
by_kind = collections.Counter(line.split()[0] for line in vectors.decode().splitlines())
tests = Path("tests.lsrk").read_text()
match = re.search(r"(\d+)/(\d+) passed .*Native -O3 == ASan/UBSan == Pilot",
                  Path("tests.log").read_text())
assert match and match[1] == match[2]
total = tests.count("pub fn test_gc_views_")
faults = tests.count("pub fn test_gc_views_refuse_")
assert total == int(match[1]) == int(Path("wasm.log").read_text().split()[0])
assert faults and total > faults

graph = Path("graph/native.log").read_text()
graph_result = re.search(r"(\d+)/(\d+) passed", graph)
assert graph_result and graph_result[1] == graph_result[2]
assert Path("graph/wasm.log").read_text().strip() == "anchor imports passed on wasm32"
lens_wasm = Path("lens-wasm.log").read_text().splitlines()
if len(lens_wasm)==1:
    assert lens_wasm[0].startswith("not run: rustc wasm32-unknown-unknown")
else:
    assert [row.split()[0] for row in lens_wasm] == ["release","debug"]
    assert all(int(n)>0 for row in lens_wasm for n in row.split()[1:])
owners = {}
for name in ("layer","snapshot","scene","directory","pending","reading"):
    run = Path("layers",name+".tests").read_text()
    match = re.search(r"(\d+)/(\d+) passed", run)
    assert match and match[1] == match[2] and int(match[1]) > 0
    count = int(match[1])
    entry = "views_pending" if name == "pending" else name
    assert Path("layers",name+".run").read_text().strip() == f"{entry} Wasm passed {count} imported tests"
    owners[name] = dict(native_sanitized_pilot=count, wasm32=count,
                        archive_sha256=hashlib.sha256(Path("lib"+name+".a").read_bytes()).hexdigest(),
                        source_sha256=hashlib.sha256(Path(name+".lsrk").read_bytes()).hexdigest())
providers = {}
for name in ("rigslot","anchorkey","pieces","overlayroot","scopeloans"):
    path = Path("providers")
    match = re.search(r"(\d+)/(\d+) passed", (path/(name+".tests")).read_text())
    assert match and match[1] == match[2] and int(match[1]) > 0
    count = int(match[1])
    run = (path/(name+".run")).read_text().splitlines()
    assert run[0] == f"{name} Wasm passed {count} imported tests"
    n = len((root.parent/"oracle/base"/(name+".txt")).read_text().split())
    assert run[1] == f"Wasm matched {n} Rust {name} observations"
    providers[name] = dict(native_sanitized_pilot=count, wasm32=count, rust_observations=n)
turns = Path("turns.rust").read_bytes()
assert turns == Path("turns.k").read_bytes() and len(turns.splitlines()) >= 1024
rustc = subprocess.check_output(["rustc", "--version"], text=True).strip()
assert rustc.startswith("rustc 1.100.1 ")
count, *operations = Path("generated.log").read_text().split()
assert int(count) >= 1_000_000
assert operations == ["anchor_store", "anchor_find", "same_save", "ordered_instance", "ordered_ordinal", "proof_row", "look_name",
                      "page_store", "page_find", "extent", "pixels", "lens", "live_project"]
contract = [row.split() for source in ("sites.tsv","shared.tsv") for row in (root/"oracle/adapter"/source).read_text().splitlines()]
entries = Path("entry-names").read_text().splitlines()
observed = Path("observed-sites").read_text().splitlines()
assert entries == [name for path, name, count in contract]
assert [row.split()[1] for row in observed] == [name for path, name, n in contract for _ in range(int(n))]
assert entries and len(entries) == len(set(entries))
stock = Path("stock-refusals").read_text().splitlines()
assert stock == entries
multiple = {name for path, name, n in contract if int(n) > 1}
singles = [row for row in observed if row.split()[1] in multiple]
replaced = entries
assert Path("bypass.log").read_text().splitlines() == (
    ["refused " + e for e in entries + singles] + ["refused replacement "+e for e in replaced])
discarded = Path("discarded").read_text().splitlines()
assert discarded == ["refused discard gc_views_pixels"]
combined = re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual",
                     Path("combined.log").read_text())
assert combined and int(combined[1]) + int(combined[3]) == int(combined[2])

render = {}
for row in Path("render.log").read_text().splitlines():
    name, *calls = row.split()
    assert name not in render and calls and set(calls) <= set(entries)
    render[name] = calls
passed = re.findall(r"^test render::(\w+) \.\.\. ok$", Path("exact-game-core.log").read_text(), re.M)
assert render and sorted(render) == sorted(passed)

with (root / "coverage.csv").open() as f:
    files = list(csv.DictReader(f))
data = dict(
    **verify(), rust=pin("exact3"), host=platform.platform(),
    rustc=rustc,
    archive_sha256=hashlib.sha256(Path("libviews.a").read_bytes()).hexdigest(),
    joined_sha256=hashlib.sha256(Path("views.lsrk").read_bytes()).hexdigest(),
    rung1=dict(command="laser verify views.lsrk --lean --target=TARGET --json + laser build views.lsrk --lean --release --target=TARGET",
               native64=verified("native64"), wasm32=verified("wasm32")),
    rung2=dict(command="cargo build --offline --locked --release -p exact-game-core, record, cmp, laser test tests.lsrk, laser build replay.lsrk --lean --release --target=wasm32, node oracle/wasm.mjs, oracle/modules.sh, oracle/bytes.sh",
               vectors=sum(by_kind.values()), kinds=dict(sorted(by_kind.items())),
               vector_sha256=hashlib.sha256(vectors).hexdigest(),
               native_sanitized_pilot=total, wasm32=total, mutations_refused=faults,
               generated_per_entry=dict.fromkeys(operations, int(count)),
               regular_tests=total-faults,
               imports=dict(native_sanitized_pilot=int(graph_result[1]),
                            wasm32=Path("graph/wasm.log").read_text().strip(),
                            source_sha256=hashlib.sha256(Path("graph/anchors.lsrk").read_bytes()).hexdigest())),
    rung3=dict(owners=owners, providers=providers, lens_wasm=lens_wasm, generated_frames=len(turns.splitlines()),
               frames_sha256=hashlib.sha256(turns).hexdigest(),
               core=cargo("exact-game-core"), dependent=cargo("exact-game-camera"),
               cases_by_module=case_counts(),
               command="laser build combined.lsrk --lean --release --target=native64 --emit-abi combined --static-lib libcombined.a",
               archive_sha256=hashlib.sha256(Path("libcombined.a").read_bytes()).hexdigest(),
               joined_sha256=hashlib.sha256(Path("combined.lsrk").read_bytes()).hexdigest(),
               approved=int(combined[1]), residual=int(combined[3]),
               entries=len(entries), stock_preflight_refused=len(stock),
               discard_refused=discarded, bypasses_refused=entries, skip_count=len(entries),
               observed_sites=observed,
               individual_site_bypasses_refused=singles, replacements_refused=replaced, render_calls=render,
               bun=Path("bun-version").read_text().strip(),
               files=[f["rust_path"] for f in files if f["rung"] == "3"]))
Path("evidence.json").write_text(json.dumps(data, indent=2) + "\n")
