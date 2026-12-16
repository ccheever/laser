"""Extended typed replay. Preserve the lead's numeric stage and its scratch files."""
import collections
import json
import os
import re
import shutil
import sys
from pathlib import Path
from prepare import support
import integration
import project

sys.path.insert(0, "../oracle")
import fault_run
import faults
import samples
import group as g

s = g.S / "typed"
s.mkdir(exist_ok=True)
g.S = s
root = Path.cwd()
run = g.run
laser = g.laser
sources = Path("join.txt").read_text().splitlines()
bindings = s / "abi/observations.rs"

def build():
    unit = project.stage(s)
    src = unit.read_text()
    out = run([laser, "build", unit, "--release", "--lean", "--emit-abi", s / "abi",
               "--static-lib", s / "libobservations.a"], "typed-lean")
    yes, total = map(int, re.search(r"LEAN (\d+)/(\d+)", out).groups())
    (s / "unit.lsrk").write_text(src)
    return dict(approved=yes, total=total, residual=total-yes, sha256=fault_run.digest(src.encode()))

def stage(harvest):
    ws = s / "gpu"
    if ws.exists():
        shutil.rmtree(ws)
    shutil.copytree(g.rust / "gpu", ws, ignore=shutil.ignore_patterns("target", ".git"))
    crate = ws / "vulkan"
    module = crate / "tests/support/processor.rs"
    module.write_text(support(module.read_text(), harvest))
    return ws / "Cargo.toml"

def harvest(entries):
    manifest = stage(True)
    binding = bindings.read_text()
    def bypass(m):
        return m[0]+f'\n    if std::env::var("GV_BYPASS").as_deref()==Ok("{m[1]}") {{return Ok(Default::default())}}\n'
    (s / "bridge.rs").write_text(re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{", bypass, binding))
    run(["rustc", "--edition=2024", "--crate-type=rlib", "--crate-name", "bridge", s / "bridge.rs",
         "-L", f"native={s}", "-lstatic=observations", "-o", s / "libbridge.rlib"], "typed-bridge")
    out = run(["cargo", "rustc", "--release", "--offline", "--locked", "--manifest-path", manifest,
               "-p", "exact-gpu-vulkan", "--test", "admission", "--message-format=json", "--",
               "--cfg", "harvest", "--extern", f"bridge={s}/libbridge.rlib"], "typed-cargo")
    binary, = [a["executable"] for a in map(json.loads, out.splitlines()) if a.get("executable")]
    trace = s / "trace"
    trace.unlink(missing_ok=True)
    generated = "processor::generated_observations"
    # The stream runs separately so it never becomes a million-line snapshot.
    log = run([binary, "--exact", generated, "--nocapture"], "generated")
    seed, count, reasons = re.search(r"observations (\d+) (\d+) (\[.*\])", log).groups()
    totals = json.loads(reasons)
    assert int(count) >= 1_000_000 and len(totals)==14 and min(totals)>0 and sum(totals)==int(count)
    stream = dict(seed=int(seed), identity_inputs=int(count), order_inputs=int(count),
                  summary_inputs=int(count), record_inputs=int(count), results=totals)
    args = [binary, "processor", "--test-threads=1", "--skip", generated]
    output = run(args, "typed-native", env={"GV_TRACE":str(trace)})
    tests = re.findall(r"^test (processor_tests::\w+) \.\.\. ok$", output, re.M)
    assert tests and "0 failed" in output
    calls = collections.defaultdict(collections.Counter)
    vectors = {}
    for row in trace.read_text().splitlines():
        test, data = row.split("\t")
        entry = json.loads(data)[0]
        calls[test][entry] += 1
        vectors[data] = entry
    assert set(vectors.values()) == set(entries)
    for entry in entries:
        name = next(t for t, c in calls.items() if c[entry] and t.startswith("processor::"))
        log = run([binary, "--exact", name], "skip-"+entry, (101,), {"GV_BYPASS":entry})
        assert "FAILED" in log and "differential "+entry in log
    fixed = Path("oracle/observations")
    captured = "".join(v+"\n" for v in vectors)
    if g.mode == "record":
        fixed.write_text(captured)
    assert captured == fixed.read_text()
    return dict(tests=tests, calls=calls, generated=stream, bypasses_refused=entries,
                sha256=fault_run.digest(captured.encode()))

def replay(entries):
    oracle = s / "oracle"
    oracle.mkdir(exist_ok=True)
    shutil.copyfile("oracle/observations", oracle / "vectors")
    shutil.copyfile("oracle/loan.lsrk", oracle / "guards.lsrk")
    os.chdir(s)
    try:
        result = g.replay(entries)
    finally:
        os.chdir(root)
    return result

def wasm(label, source, result):
    binary = s / (label+".wasm")
    unit = s / (label+".lsrk")
    unit.write_bytes(fault_run.test_exports(source.read_bytes()))
    out = run([laser, "build", unit, "--target=wasm32", "--release", "--lean",
               "-o", binary], label+"-wasm")
    match = re.search(r"LEAN (\d+)/(\d+)", out)
    result["wasm_lean"] = list(map(int, match.groups()))
    result["wasm"] = int(run(["node", "../oracle/wasm.cjs", binary], label+"-node"))
    assert result["wasm"] == result["tests"]

def main():
    data = json.loads(Path("evidence.json").read_text())
    version = run([laser,"--version"],"version").strip()
    assert "git="+os.environ["K_PIN"] in version
    stats = dict(version=version, lean=build())
    entries = re.findall(r"@export_abi\npub fn (gv_\w+)", "\n".join(Path(f).read_text() for f in sources if f!="processor.lsrk"))
    stats["native"] = harvest(entries)
    stats["replay"] = replay(entries)
    stats["samples"] = samples.check(g, s)
    wasm("columns", s.parent/"replay.lsrk", data["replay"])
    wasm("portable", s/"replay.lsrk", stats["replay"])
    wasm("sample_test", s/"samples.lsrk", stats["samples"])
    assert set(stats["native"]["tests"]) <= stats["native"]["calls"].keys()
    stats["suite"] = integration.compare(g, stage, s, bindings, stats["native"]["tests"])
    stats["mutations"] = faults.campaign(s, sources)
    stats["commands"] = g.commands
    data["observations"] = stats
    Path("evidence.json").write_text(json.dumps(data, indent=2)+"\n")

if __name__ == "__main__":
    main()
