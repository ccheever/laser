"""Harvest real State::events, visit, count_states and the five named paths."""
import hashlib
import json
import os
import re
import shutil
from pathlib import Path
from driver import compile_test


def stage(g, here):
    crate = g.S / "gpu/vulkan"
    tests = crate / "tests"
    support = tests / "support"
    walk = (support / "presentation_walk.rs").read_text()
    paths = (support / "presentation_witnesses.rs").read_text()
    queue = (here.parent / "queue/oracle/queue.in").read_text().split("#[test]")[0]
    lib = (crate / "src/lib.rs").read_text()
    gen = (g.rust / "gpu/vulkan/src/generation.rs").read_text()
    queue += "impl Queue {\n" + lib[lib.index("    fn reap("):lib.index("    fn complete_front(")]
    queue += gen[gen.index("    pub(super) fn publish_faults"):gen.index("\n}\n\n/// Retries")] + "\n}\n"
    # Boundary::check alone requires the physical device's Flight fields.
    boundary = (support / "surface_boundary.rs").read_text()
    boundary = (boundary[:boundary.index("impl Boundary {\n    /// Reconstructs")] +
                boundary[boundary.index("impl Boundary {\n    pub fn outstanding_fences"):])
    (support / "walk_boundary.rs").write_text(boundary)
    sections = [
        "use surface_boundary::{Boundary, Event as Native, Profile};",
        walk[walk.index("fn native_lifetime"):walk.index("type Handles")],
        walk[walk.index("#[test]", walk.index("fn seeded_credit")):walk.index("#[test]", walk.index("fn seeded_simulated_signal"))],
        (here / "oracle/model.rs").read_text(),
        (here / "oracle/seeds.rs").read_text(),
        "mod flight {\n" + queue + (here / "oracle/queue.rs").read_text() + "\n}",
        walk[walk.index("#[derive(Default)]\nstruct Reading"):walk.index("fn subtree_log")],
        walk[walk.index("const DEPTH:"):walk.index("#[test]", walk.index("const DEPTH:"))],
        walk[walk.index("fn count_states"):walk.index("#[test]", walk.index("fn count_states"))],
        paths[paths.index("fn event"):paths.index("fn miss_idle")],
        paths[paths.index("pub(super) fn walk"):paths.index("#[test]")],
    ]
    (tests / "walk_model.rs").write_text("\n".join(sections))
    original = (tests / "presentation.rs").read_text()
    original = original[:original.index("mod surface_boundary {")] + (
        '#[path = "support/walk_boundary.rs"] mod surface_boundary;\n' + original[original.index("mod trace {"):])
    (tests / "gv_model.rs").write_text(original + '\nmod walk_model;\n')
    return compile_test(g, "gv_model", "model-build")


def build(g, here):
    parent = here.parent
    for name in ("shared", "shared/generation", "shared/context", "shared/native_result", "shared/surface"):
        shutil.copy(parent / (name + ".lsrk"), g.S)
    units = [here / "oracle/adapter/rows.lsrk", parent / "present/present.lsrk",
             parent / "queue/queue.lsrk", parent / "adapter/submit.lsrk"]
    src = "\n".join(path.read_text() for path in units)
    (g.S / "unit.lsrk").write_text(src)
    out = g.run([g.laser, "build", g.S / "unit.lsrk", "--release", "--lean",
                 "--emit-abi", g.S / "abi", "--static-lib", g.S / "libunit.a"], "rows-lean")
    yes, total = map(int, re.search(r"LEAN (\d+)/(\d+)", out).groups())
    binding = (g.S / "abi/unit.rs").read_text()
    # Keep the call site in the test binary visible to the bypass controls.
    binding = re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",
                     r'\g<0>\n    if std::env::var("GV_BYPASS").as_deref()==Ok("\1"){return Ok(99)}', binding)
    # Damage one returned value after the call. A shadow Rust fallback
    # that ignores K would still pass the unmodified test.
    faults = {
        "gv_present_acquire": "return Ok(4)",
        "gv_present_extent": "return Ok(0)",
        "gv_present_queued": "if out_ret == 1 { return Ok(2) }",
        "gv_queue_faults": "q[1]=0",
        "gv_walk_gate": "return Ok(1)",
    }
    for entry, change in faults.items():
        at = binding.index("    Ok(out_ret)", binding.index("pub fn " + entry + "("))
        hook = """
    if std::env::var("GV_WALK_WRONG").as_deref()==Ok("ENTRY") { CHANGE }
    if let Some(path) = std::env::var_os("GV_WALK_CALLS") {
        use std::io::Write;
        writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(), "ENTRY").unwrap();
    }
""".replace("ENTRY", entry).replace("CHANGE", change)
        binding = binding[:at] + hook + binding[at:]
    (g.S / "bridge.rs").write_text(binding)
    g.run(["rustc", "--edition=2024", "--crate-type=rlib", "--crate-name", "bridge",
           g.S / "bridge.rs", "-L", f"native={g.S}", "-lstatic=unit", "-o", g.S / "libbridge.rlib"], "rows-bridge")
    return dict(approved=yes, total=total, residual=total-yes)


def run(g, here, record):
    os.chdir(here)
    lean = build(g, here)
    binary = stage(g, here)
    args = [binary, "--exact", "walk_model::prefixes", "--nocapture", "--test-threads=1"]
    control = "walk_model::seeded_simulated_signal_is_no_native_destruction_evidence"
    simulated = g.run([binary, "--ignored", "--exact", control], "seeded-signal")
    assert "1 passed" in simulated
    capture = g.S / "rows"
    trace = g.S / "trace"
    env = dict(GV_TRACE=str(trace), GV_ROWS=str(capture))
    log = g.run(args, "model", env=env)
    assert "1 passed" in log
    profiles = re.findall(r"walk-count (\w+) (\d+) (\d+) (\d+) (\d+) (\d+) (\d+) (\d+)", log)
    assert len(profiles) == 4
    keys = ["images", "first", "prefixes", "states", "compound", "abandonments", "witnesses"]
    profiles = [dict(fenced=row[0]=="true", **dict(zip(keys, map(int, row[1:])))) for row in profiles]
    digest = hashlib.sha256()
    with trace.open("rb") as f:
        for block in iter(lambda: f.read(1048576), b""):
            digest.update(block)
    rows = Path("oracle/vectors")
    fingerprint = Path("oracle/order.sha256")
    if record:
        shutil.copy(capture, rows)
        fingerprint.write_text(digest.hexdigest()+"\n")
    assert rows.read_bytes() == capture.read_bytes()
    assert fingerprint.read_text().strip() == digest.hexdigest()
    entries = sorted({json.loads(line)[0] for line in rows.read_text().splitlines()})
    for name in entries:
        log_skip = g.run(args, "skip-model-" + name, (101,), {**env, "GV_BYPASS":name, "GV_TRACE":str(g.S/"skip-trace")})
        assert "walk " + name in (g.S / ("skip-model-" + name + ".log")).read_text()
    result = g.replay(entries)
    return dict(lean=lean, rust_control=control, profiles=profiles, checks=int(re.search("walk-checks (\\d+)",log)[1]),
                refused=entries, trace_sha256=digest.hexdigest(), replay=result)
