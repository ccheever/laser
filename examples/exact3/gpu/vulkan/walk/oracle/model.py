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
    sections = [
        (here / "oracle/model.rs").read_text(),
        walk[walk.index("#[derive(Default)]\nstruct Reading"):walk.index("fn subtree_log")],
        walk[walk.index("const DEPTH:"):walk.index("#[test]", walk.index("const DEPTH:"))],
        walk[walk.index("fn count_states"):walk.index("#[test]", walk.index("fn count_states"))],
        paths[paths.index("fn event"):paths.index("fn miss_idle")],
        paths[paths.index("pub(super) fn walk"):paths.index("#[test]")],
    ]
    (tests / "walk_model.rs").write_text("\n".join(sections))
    original = (tests / "presentation.rs").read_text()
    (tests / "gv_model.rs").write_text(original + '\nmod walk_model;\n')
    with (crate / "src/present.rs").open("a") as f:
        f.write("""
pub(super) fn walk_class(result: R) -> u32 {
    queued(Err(result)) as u32
}
""")
    return compile_test(g, "gv_model", "model-build")


def build(g, here):
    parent = here.parent
    for name in ("shared", "shared/generation", "shared/context", "shared/native_result", "shared/surface"):
        shutil.copy(parent / (name + ".lsrk"), g.S)
    units = [here / "oracle/adapter/rows.lsrk", parent / "present/present.lsrk",
             parent / "queue/queue.lsrk"]
    src = "\n".join(path.read_text() for path in units)
    (g.S / "unit.lsrk").write_text(src)
    out = g.run([g.laser, "build", g.S / "unit.lsrk", "--release", "--lean",
                 "--emit-abi", g.S / "abi", "--static-lib", g.S / "libunit.a"], "rows-lean")
    yes, total = map(int, re.search(r"LEAN (\d+)/(\d+)", out).groups())
    binding = (g.S / "abi/unit.rs").read_text()
    # Keep the call site in the test binary visible to the bypass controls.
    binding = re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",
                     r'\g<0>\n    if std::env::var("GV_BYPASS").as_deref()==Ok("\1"){return Ok(99)}', binding)
    def trace(match):
        return match[0] + """
    if std::env::var("GV_WALK_STOP").as_deref()==Ok("ENTRY") {
        eprintln!("missing ENTRY");
        std::process::exit(86);
    }
    if let Some(path) = std::env::var_os("GV_WALK_CALLS") {
        use std::io::Write;
        writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(), "ENTRY").unwrap();
    }
""".replace("ENTRY", match[1])
    binding = re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{", trace, binding)
    (g.S / "bridge.rs").write_text(binding)
    g.run(["rustc", "--edition=2024", "--crate-type=rlib", "--crate-name", "bridge",
           g.S / "bridge.rs", "-L", f"native={g.S}", "-lstatic=unit", "-o", g.S / "libbridge.rlib"], "rows-bridge")
    return dict(approved=yes, total=total, residual=total-yes)


def run(g, here, record):
    os.chdir(here)
    lean = build(g, here)
    binary = stage(g, here)
    args = [binary, "--exact", "walk_model::prefixes", "--nocapture", "--test-threads=1"]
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
    return dict(lean=lean, profiles=profiles, checks=int(re.search("walk-checks (\\d+)",log)[1]),
                refused=entries, trace_sha256=digest.hexdigest(), replay=result)
