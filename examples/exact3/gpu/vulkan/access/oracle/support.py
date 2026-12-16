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
    # fixtures.rs calls scene() on every host. The pinned manifest only
    # supplies its dev dependency on Vulkan targets. Move that exact entry
    # in the scratch workspace, leaving corpus build dependencies alone.
    manifest = ws / "vulkan/Cargo.toml"
    original = manifest.read_text()
    fixture = 'exact-gpu-web-fixture = { path = "../web/fixture" }\n'
    dev = "[dev-dependencies]\n"
    assert original.count(fixture) == original.count(dev) == 1
    manifest.write_text(original.replace(fixture, "").replace(dev, dev + fixture))
    metadata = json.loads(run(["cargo", "metadata", "--offline", "--locked", "--no-deps",
                               "--format-version", "1", "--manifest-path", manifest], "support-manifest"))
    package = next(p for p in metadata["packages"] if p["name"] == "exact-gpu-vulkan")
    dependency, = [d for d in package["dependencies"]
                   if d["kind"] == "dev" and d["name"] == "exact-gpu-web-fixture"]
    assert dependency["target"] is None and not dependency["optional"]
    assert Path(dependency["path"]).resolve() == (ws / "web/fixture").resolve()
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
    # The fixture module and the inspected command pairs are copied from the pin.
    # Only the closure that would run two real executors is supplied by the test.
    indirect = (tests / "support/indirect_readback.rs").read_text()
    pairs = "use super::{fixtures,device_frames};use exact_gpu_device::*;use Command::*;\n"
    pairs += indirect[indirect.index("pub(super) fn draws_indirect"):indirect.index("#[test]")]
    pairs += "pub fn each(mut compare:impl FnMut(&str,&Frame,&Frame)){\n"
    pairs += indirect[indirect.index("    let strip = fixtures::cases()"):indirect.index("    assert!(failures.is_empty()")] + "}\n"
    (src / "access_pairs.rs").write_text(pairs)
    (src / "access_barrier.rs").write_text(hazards[hazards.index("pub(super) fn buffer_barrier("):hazards.index("pub(super) const TRANSFER_WRITE")])
    transfer = (src / "transfer.rs").read_text().replace("use crate::{", "use super::{", 1)
    (src / "stock_transfer.rs").write_text(transfer)
    (src / "access_transfer.rs").write_text(transfer[:transfer.index("const CHUNK")] +
        transfer[transfer.index("#[derive(Clone, Copy, PartialEq, Eq)]"):transfer.index("impl Belt {")] +
        (root / "adapter/transfer.in").read_text())
    for name in ("effect", "buffer"):
        shutil.copyfile(root / "adapter" / (name + ".in"), src / ("access_" + name + ".rs"))
    harness += "mod timed { use bridge as laser;\n" + (root / "adapter/ticket.in").read_text()
    harness += (root / "timed.in").read_text() + "}\n"
    harness += (root / "indirect.in").read_text()
    (tests / "access_support.rs").write_text(harness)
    summary = {"fixture": dependency["name"], "fixture_target": dependency["target"]}
    cmd = ["cargo", "rustc", "--release", "--manifest-path", ws / "Cargo.toml",
           "--offline", "--locked", "-p", "exact-gpu-vulkan", "--test", "access_support",
           "--features", "surface-tests", "--message-format=json", "--", "--extern", f"bridge={S}/libbridge.rlib"]
    build = run(cmd + ["-C", "overflow-checks=no", "-C", "debug-assertions=yes"], "support-build")
    binary = next(a["executable"] for a in map(json.loads, build.splitlines())
                  if a.get("executable") and a["target"]["name"] == "access_support")
    args = [binary, "--nocapture", "--test-threads=1"]
    env = {"GV_SAMPLES": str(samples), "GV_PERIODS": str(1_000_000 if samples >= 1024 else 1024)}
    out = run(args, "support", env=env)
    count = int(re.search(r"test result: ok\. (\d+) passed", out)[1])
    assert count == harness.count("#[test]") and count > 0
    summary["tests"] = count
    for name, keys in [("trace", ["cases", "batches", "filtered"]),
                       ("periods", ["per_entry", "none", "some"]),
                       ("indirect", ["pairs", "windows", "bytes"])]:
        row = re.search("access_" + name + r" ([0-9 ]+)", out)
        assert row, out
        values = list(map(int, row[1].split()))
        assert len(values) == len(keys) and min(values) > 0
        summary[name] = dict(zip(keys, values))
    periods = summary["periods"]
    assert periods["per_entry"] == periods["none"] + periods["some"] == int(env["GV_PERIODS"])
    assert summary["trace"]["cases"] == 7 * samples
    assert summary["indirect"]["windows"] >= 2 * summary["indirect"]["pairs"]
    for entry, test in [("gv_access_legacy", "recorded_barriers"),
                        ("gv_transfer_push", "indirect_windows"),
                        ("gv_transfer_bind", "indirect_windows"),
                        ("gv_transfer_publish", "indirect_windows"),
                        ("gv_timestamp_bind", "indirect_windows"),
                        ("gv_timestamp_claim", "indirect_windows"),
                        ("gv_transfer_replies", "indirect_windows"),
                        ("gv_access_window", "indirect_windows")]:
        failure = run([binary, "--exact", test], "support-skip-" + entry, (101,),
                      {**env, "GV_BYPASS": entry})
        assert test + " ... FAILED" in failure, failure
        summary.setdefault("bypasses_refused", []).append(entry)
    def charge(log):
        row = re.search(r"access_charge (\d+) (\d) (\d)", log)
        assert row, log
        n, checks, debug = map(int, row.groups())
        assert n > 0
        return dict(cases=n, overflow=checks, debug=debug)
    wrapped = charge(out)
    assert wrapped["overflow"] == 0 and wrapped["debug"] == 1
    checked_build = run(cmd + ["-C", "overflow-checks=yes", "-C", "debug-assertions=no"], "support-checked-build")
    checked_binary = next(a["executable"] for a in map(json.loads, checked_build.splitlines())
                          if a.get("executable") and a["target"]["name"] == "access_support")
    checked = charge(run([checked_binary, "--exact", "checked_charge", "--nocapture"], "support-checked"))
    assert checked["overflow"] == 1 and checked["debug"] == 0 and checked["cases"] == wrapped["cases"]
    summary["charges"] = [wrapped, checked]
    print("support", summary, flush=True)
    return summary

if __name__ == "__main__":
    import os, sys
    sys.path.insert(0,str(Path("../oracle").resolve()))
    os.environ["S"]=str(Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"vulkan_access")
    import group
    support(group.S,group.rust,group.run,16)
