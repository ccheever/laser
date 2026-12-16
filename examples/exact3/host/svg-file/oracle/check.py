"""Rebuild K, harvest the pin, test portable results and link the native adapter."""
from samples import verify_samples
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path

from integrate import adapt
from generated import calls, generated, trace_calls, answer_controls
from mutations import mutants, seeds
from regressions import regressions
from parts import collect, documents, joined, make_cases

d = Path(os.environ["TMPDIR"])
laser = os.environ["LASER"]
tree = d / "tree"
svg = tree / "host/svg-file"
os.environ["CARGO_TARGET_DIR"] = str(d / "cargo")
def complete_entry(report, file):
    assert report["test_report_version"] == 2 and report["entry_errors"] == 0
    entry, = report["entries"]
    assert entry["path"] == str(file) and entry["status"] == "complete", entry
    tests = entry["tests"]
    assert tests and all(t["status"] in ("passed", "failed") for t in tests)
    assert sum(t["status"] == "passed" for t in tests) == report["passed"]
    assert sum(t["status"] == "failed" for t in tests) == report["failed"]
    entry["path"] = "$TMPDIR/" + file.name


def identify():
    compiler = os.environ.get("LASER_PIN") or os.environ.get("K_PIN")
    if not compiler:
        compiler = subprocess.check_output(
            ["git", "-C", Path(laser).resolve().parent, "rev-parse", "HEAD"], text=True
        ).strip()
    rustc = subprocess.check_output(["rustc","--version"],text=True).strip()
    assert rustc.startswith("rustc 1.100.1 "), rustc
    return dict(rust=os.environ["EXACT3_PIN"],compiler=compiler,rustc=rustc,
                host=platform.platform(),commands=[])


def check_base():
    snapshots = sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"))
    latest = snapshots[-1]
    result = {}
    for file in sorted(Path("vendor/base").glob("*.lsrk")):
        matches = [s for s in snapshots if (s/file.name).is_file()
                   and file.read_bytes()==(s/file.name).read_bytes()]
        assert matches, f"{file} differs from every base snapshot"
        print(file, "matches base snapshot", matches[-1].name, flush=True)
        assert matches[-1]==latest, f"refresh {file} from {latest}"
        result[file.name] = latest.name
    assert result
    return result


base = check_base()
if sys.argv[1:] == ["k-only"]:
    source = d / "svg.lsrk"
    source.write_text(joined())
    for target in (["--static-lib",d/"libsvg.a"],["--target=wasm32","-o",d/"svg.wasm"]):
        subprocess.run([laser,"build",source,"--release","--lean",*target],check=True)
    sys.exit()

rust = Path(os.environ["RUST_TREE"])
results = identify()
results['base'] = base


def run(*args, cwd=None, reject=False):
    p = subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    label = " ".join(map(str,args)).replace(laser,"laser").replace(str(d),"$TMPDIR")
    results["commands"].append([label,p.returncode])
    if bool(p.returncode)!=reject:
        print(p.stdout[-3000:])
        raise RuntimeError(label)
    print(label,p.returncode,flush=True)
    return p.stdout


def cargo(*args):
    return run("cargo","test","--offline","--locked","-p","exact-svg-file",*args,cwd=tree)


def passing(log):
    names=sorted(re.findall(r"^test (.+?) \.\.\. ok$",log,re.M))
    count=sum(map(int,re.findall(r"test result: ok. (\d+) passed",log)))
    assert names and len(names)==count, (names,count)
    return names


def original_tests():
    return {"exact-svg-file":passing(cargo()),"contract-lower":passing(run(
        "cargo","test","--offline","--locked","-p","contract-lower",cwd=tree))}


def wide_bounds():
    path = svg/"src/css.rs"
    saved = path.read_text()
    try:
        path.write_text(saved + Path("oracle/wide.rs").read_text())
        return passing(cargo("--lib","--","--exact","css::wide_bounds"))
    finally:
        path.write_text(saved)


def dump(label):
    output = d / label
    output.unlink(missing_ok=True)
    os.environ["SVG_DUMP"] = str(output)
    log = cargo("--test","documents","--","--nocapture","--test-threads=1")
    # --nocapture interleaves tree vectors with the individual names.
    count=int(re.search(r"test result: ok. (\d+) passed",log)[1])
    assert count>0
    if label=="stock":
        results["document_tests"]=count
    else:
        assert results["document_tests"]==count
    return log


code = joined()
file = d / "svg.lsrk"
file.write_text(code)
build = json.loads(run(laser,"build",file,"--release","--lean","--emit-abi",d,
                       "--static-lib",d/"libsvg.a","--json"))
results["rung1"] = {"approved":build["lean_approved"],
                    "residual":build["lean_total"]-build["lean_approved"]}
lib = (rust/"host/svg-file/src/lib.rs").read_text()
if "bench" in sys.argv:
    driver = Path("oracle/bench.rs").read_text()
    driver += lib[lib.index("pub fn sniff("):lib.index("/// The natural size a header")]
    (d/"bench.rs").write_text(driver+'\ninclude!("svg.rs");\n')
    run("rustc","--edition=2021","-O",d/"bench.rs","-L",d,"-lstatic=svg","-o",d/"bench")
    samples = run("python3","oracle/measure.py",d/"bench")
    print(samples)
    (d/"bench.txt").write_text(samples)
    sys.exit()

shutil.copy("oracle/unicode.rs", d)
run("rustc","--edition=2021","-O",d/"unicode.rs","-L",d,"-lstatic=svg","-o",d/"unicode")
results["unicode_scalars"] = int(run(d/"unicode"))
assert results["unicode_scalars"] == 0x110000 - 0x800

# Rebuild only this package in the scratch workspace. The reference stays intact.
if tree.exists():
    shutil.rmtree(tree)
shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
(svg/"src/lib.rs").touch()
(svg/"tests").mkdir(exist_ok=True)
baseline = original_tests()
results['wide_bounds'] = wide_bounds()
entry_tests = trace_calls(svg,run,stock=True)
results["stock_missing_calls"]=entry_tests
harvest = svg/"tests/harvest.rs"
harvest.write_text(collect(lib,(svg/"src/xml.rs").read_text()))
log = cargo("--test","harvest","--","--nocapture","--test-threads=1")
harvest.unlink()
docs = svg/"tests/documents.rs"
docs.write_text(documents(lib))
counts,cases = make_cases(log+dump("stock"))
results["vectors"] = counts
file = d/"cases.lsrk"
file.write_text(code+cases)
r = json.loads(run(laser,"test",file,"--json"))
complete_entry(r, file)
assert r["ok"] and r["passed"]>=sum(counts.values())
results["rung2"] = r
run(laser,"build",file,"--release","--lean","--target=wasm32","-o",d/"svg.wasm")
results["wasm"] = int(run("node","oracle/wasm.js",d/"svg.wasm"))
assert results["wasm"]==r["passed"]

def check_mutations(name, edits):
    source, expected = mutants(code, cases, edits)
    file = d / (name+".lsrk")
    file.write_text(source)
    log = run(laser, "test", file, reject=True)
    failed = re.findall(r"FAIL (test_seed_\d+):", log)
    assert sorted(failed)==sorted(expected), (set(expected)-set(failed),log[-900:])
    return len(failed)


results["mutations"] = check_mutations("mutants", seeds)
results["followup_mutations"] = check_mutations("followups", list(regressions()))

adapt(svg,d)
dump("adapter")
docs.unlink()
run("cmp",d/"stock",d/"adapter")
with (d/"stock").open("rb") as f:
    answers = [hashlib.sha256(line).hexdigest() for line in f]
results["documents"] = {"compared":len(answers),"bytes":(d/"stock").stat().st_size}
assert Path("oracle/documents.sha256").read_text().splitlines()==answers, "document fingerprints differ"
adapted = original_tests()
assert adapted==baseline, {k:set(v)^set(baseline[k]) for k,v in adapted.items()}
results["rung3"] = {k:len(v) for k,v in adapted.items()}
assert wide_bounds()==results['wide_bounds']
assert calls(svg,run)==entry_tests
results["ffi_returns"]=trace_calls(svg,run)
results["discard_refused"]=answer_controls(svg,rust,run,entry_tests)
results["generated"],results["paged"] = generated(svg,rust,run)
results["bypass"] = calls(svg,run,skip=True)
with (svg/"src/lib.rs").open("a") as out:
    out.write("\n"+Path("oracle/capacity.rs").read_text())
results["adapter_capacity"]=passing(cargo("--lib","--","--exact","check_scan_capacity","page_boundaries"))
assert results["adapter_capacity"]==["check_scan_capacity","page_boundaries"]
results["focused_samples"]=verify_samples(results["compiler"])
(d/"evidence.json").write_text(json.dumps(results,indent=2)+"\n")
print("Evidence written to", d/"evidence.json", flush=True)
