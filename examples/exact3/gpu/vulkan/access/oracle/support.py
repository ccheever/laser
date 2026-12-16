"""Exercise the host-free portions of the original Rust fixtures with real access bindings."""
from pathlib import Path
import json
import re
import shutil


def support(S, rust, run, samples):
    root = Path("oracle")
    ws = S / "support/gpu"
    if ws.exists():
        shutil.rmtree(ws)
    shutil.copytree(rust / "gpu", ws, ignore=shutil.ignore_patterns(".git", "target"))
    src = ws / "vulkan/src"
    tests = ws / "vulkan/tests"
    hazards = (src / "hazards.rs").read_text()
    types = hazards[hazards.index("pub(super) type Stage"):hazards.index("/// The stages")]
    (src / "access_types.rs").write_text(types)
    shutil.copyfile(root / "adapter/legacy.in", src / "access_legacy.rs")
    ticks = (src / "timestamps.rs").read_text()
    (src / "access_conversion.rs").write_text(
        ticks[ticks.index("pub(super) fn convert_ticks"):ticks.index("#[cfg(test)]")])
    harness = (root / "trace.in").read_text() + (root / "periods.in").read_text()
    (tests / "access_support.rs").write_text(harness)
    summary = {}
    cmd = ["cargo", "rustc", "--release", "--manifest-path", ws / "Cargo.toml",
           "--offline", "--locked", "-p", "exact-gpu-vulkan", "--test", "access_support",
           "--message-format=json", "--", "--extern", f"bridge={S}/libbridge.rlib",
           "--cfg", 'feature="surface-tests"']
    build = run(cmd, "support-build")
    binary = next(a["executable"] for a in map(json.loads, build.splitlines())
                  if a.get("executable") and a["target"]["name"] == "access_support")
    args = [binary, "--nocapture", "--test-threads=1"]
    env = {"GV_SAMPLES": str(samples), "GV_PERIODS": str(1_000_000 if samples >= 1024 else 1024)}
    out = run(args, "support", env=env)
    count = int(re.search(r"test result: ok\. (\d+) passed", out)[1])
    assert count == harness.count("#[test]") and count > 0
    summary["tests"] = count
    for name, keys in [("trace", ["cases", "batches", "filtered"]),
                       ("periods", ["per_entry", "none", "some"])]:
        row = re.search("access_" + name + r" ([0-9 ]+)", out)
        assert row, out
        values = list(map(int, row[1].split()))
        assert len(values) == len(keys) and min(values) > 0
        summary[name] = dict(zip(keys, values))
    periods = summary["periods"]
    assert periods["per_entry"] == periods["none"] + periods["some"] == int(env["GV_PERIODS"])
    assert summary["trace"]["cases"] == 7 * samples
    for entry, test in [("gv_access_legacy", "recorded_barriers")]:
        failure = run([binary, "--exact", test], "support-skip-" + entry, (101,),
                      {**env, "GV_BYPASS": entry})
        assert test + " ... FAILED" in failure, failure
        summary.setdefault("bypasses_refused", []).append(entry)
    print("support", summary, flush=True)
    return summary

if __name__ == "__main__":
    import os, sys
    sys.path.insert(0,str(Path("../oracle").resolve()))
    os.environ["S"]=str(Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"vulkan_access")
    import group
    support(group.S,group.rust,group.run,16)
