"""Exercise the idle-only guard independently of the queue's own present call."""
import json
from pathlib import Path


def compile_test(g, target, stage):
    args = ["cargo", "rustc", "--offline", "--locked", "--release",
            "--manifest-path", g.S / "gpu/Cargo.toml", "-p", "exact-gpu-vulkan",
            "--test", target, "--message-format=json", "--", "--extern",
            f"bridge={g.S}/libbridge.rlib"]
    log = g.run(args, stage)
    return next(a["executable"] for a in map(json.loads, log.splitlines())
                if a.get("executable") and a["target"]["name"] == target)


def driver(g, here):
    tests = g.S / "gpu/vulkan/tests"
    (tests.parent / "src/present.rs").write_bytes((g.rust / "gpu/vulkan/src/present.rs").read_bytes())
    source = (tests / "presentation/driver.rs").read_text()
    case = "idle_alone_cannot_release_a_chain_with_a_given_fence"
    body = source[source.index("#[test]\nfn " + case):]
    probe = (here / "oracle/driver.rs").read_text()
    marker = "    let premature ="
    assert body.count(marker) == 1
    body = body.replace(case, "walk_idle").replace(marker, probe + marker)
    wait = "cx.wait_wsi(finished.raw).unwrap();"
    body = body.replace(wait, wait + '\nassert!(cx.ledger.borrow().presents[&fence].signalled);\nassert_eq!(q[3], pending, "driver differential");')
    (tests / "walk_driver.rs").write_text(source + "\n" + body)
    target = "gv_driver"
    src = (tests / "presentation.rs").read_text()
    (tests / (target + ".rs")).write_text(src.replace("presentation/driver.rs", "walk_driver.rs"))
    binary = compile_test(g, target, "driver-build")
    args = [binary, "--test-threads=1", "ffi::"]
    log = g.run(args, "driver")
    assert "2 passed" in log and case in log and "ffi::walk_idle" in log
    log = g.run(args, "driver-skip", (101,), {"GV_BYPASS": "gv_present_queued"})
    assert "driver differential" in log
    before = [0, 0, 1, 0, 0]
    vector = ["gv_present_queued", before, [0, 0, 1, 1, 0], 0]
    assert vector in map(json.loads, Path("oracle/vectors").read_text().splitlines())
    return dict(original=case, probe="walk_idle", refused="gv_present_queued", vector=vector)
