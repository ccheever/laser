"""Replay the pending idle receiver from the witnesses with a real host worker."""
from pathlib import Path
from driver import compile_test


def run(g):
    oracle = Path("../adapter/oracle")
    host = (oracle / "submit.rs").read_text()
    # Run the withheld-return block with the lead's scripted ash device.
    # It imports the pinned submit.rs for the worker and receiver.
    host = (host[:host.index("#[test]")] + host[host.index("fn delivery"):host.index("    let c=context(", host.index("fn idle("))]
            + host[host.index("    // The worker returned"):])
    host += """
#[test]
fn withheld() {
    let mut file = std::fs::File::create(std::env::var_os("GV_FLOW").unwrap()).unwrap();
    idle(&mut file);
}
"""
    (g.S/"gpu/vulkan/tests/gv_idle.rs").write_text(host.replace("runtime_bridge::", "bridge::"))
    exe = compile_test(g, "gv_idle", "idle-build", features="surface-tests")
    trace = g.S / "idle-trace"
    args = [exe, "--exact", "withheld", "--test-threads=1"]
    log = g.run(args, "idle", env={"GV_FLOW": str(trace)})
    assert "1 passed" in log
    rows = (oracle/"submit-vectors").read_text().split("start ")[-2:]
    assert trace.read_text() == "".join("start " + row for row in rows)
    g.run(args, "idle-skip", (101,), {"GV_FLOW":str(g.S/"idle-skip"), "GV_BYPASS":"gv_submit_next"})
    assert "request mismatch" in (g.S/"idle-skip.log").read_text()
    return dict(calls=len(rows), steps=trace.read_text().count("step "), bypass="gv_submit_next")
