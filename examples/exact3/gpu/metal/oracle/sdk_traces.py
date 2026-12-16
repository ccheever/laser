"""Compare selector arguments and their order with the pinned Metal code."""
import os
from pathlib import Path
import shutil


def observe(work, run):
    host = Path(os.environ["RUST_TREE"], "gpu/metal/src/ffi/timestamps.rs").read_text()
    start = host.index("pub(crate) fn sample_timestamps(")
    end = host.index("pub(crate) fn resolve_timestamps(")
    reference = work / "request_reference.rs"
    reference.write_text("use super::*;\n" + host[start:end])
    shutil.copyfile("oracle/requests.rs", work / "requests.rs")
    run(["rustc", "--edition=2024", work / "requests.rs", "-o", work / "requests"],
        "requests-build.log")
    observations = run([work / "requests"], "requests.log")
    assert observations == Path("oracle/requests.tsv").read_text()
    return len(observations.splitlines())


def check_adapter(work, run):
    # Reuse the identical observer under the actual SDK dispatcher. No
    # Objective-C object is created by this deterministic trace comparison.
    driver = Path("oracle/adapter/requests.rs").read_text()
    probe = Path("oracle/adapter/probe.rs").read_text().split("pub(crate) fn timestamp_counter_set(")[0]
    candidate = work / "request_reference.rs"
    candidate.write_text("use super::*;\n" + probe + driver)
    run(["rustc", "--edition=2024", work / "requests.rs", "-L", work, "-lstatic=gm_joined",
         "-o", work / "candidate-requests"], "candidate-requests-build.log")
    observed = run([work / "candidate-requests"], "candidate-requests.log")
    assert observed == Path("oracle/requests.tsv").read_text()


def controls(tree, cargo, run):
    # Keep the real tests untouched. The extra observation distinguishes an
    # absent attachment even when a driver returns plausible unsampled bytes.
    path = tree/"metal/src/ffi/timestamps.rs"
    source = path.read_text()
    probe = "gm_observe_render_counter_attachment"
    render = "seeded_metal_timestamp_queries_emit_some_nanos_and_survive_recovery"
    host = source + "\n" + Path("oracle/sdk_assert.rs").read_text()
    refused = []
    try:
        path.write_text(host)
        log = run(cargo(tree,"--lib",probe), "sdk-baseline.log")
        assert probe + " ... ok" in log
        for kind, anchor, bypass, test, reason in [
            ("clock", "let n = requests::gm_clock_request", "return (0,0);", render,
             "real Metal draw pass must report Some(ns)"),
            ("allocate", "let n = requests::gm_buffer_requests", 'return Err("skipped".into());', probe,
             "sample allocation"),
            ("attach", "let n = requests::gm_pass_requests", "return;", probe,
             "missing timestamp sample buffer"),
            ("diagnostic", "let n = probe::gm_probe_error", "return description.to_owned();", probe,
             "Metal counter sample buffer: failure"),
        ]:
            assert host.count(anchor) == 1, anchor
            path.write_text(host.replace(anchor, bypass + "\n    " + anchor))
            log = run(cargo(tree,"--lib",test), f"sdk-{kind}-skip.log", expected_failure=True)
            assert test+" ... FAILED" in log and reason in log, (kind, log[-1000:])
            refused.append(f"sdk {kind}: {test}")
    finally:
        path.write_text(source)
    return refused
