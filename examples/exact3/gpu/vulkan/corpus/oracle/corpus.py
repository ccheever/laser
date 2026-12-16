"""Compile unmodified test inputs from the pin, then compare against existing K owners."""
import json
import os
from pathlib import Path
import platform
import re
import shutil
import sys

from build import build
from replay import replay

here = Path.cwd()
sys.path.insert(0, str(here.parent/"oracle"))
bench = sys.argv[1:] == ["bench"]
if bench:
    sys.argv.pop()
import group as g

s = g.S
ws = s/"gpu"
crate = ws/"vulkan"
oracle = here/"oracle"
cargo = ["--offline", "--locked", "--manifest-path", ws/"Cargo.toml"]


def between(text, first, end):
    start = text.index(first)
    return text[start:text.index(end, start)]


def stage():
    if ws.exists():
        shutil.rmtree(ws)
    shutil.copytree(g.rust/"gpu", ws, ignore=shutil.ignore_patterns(".git", "target"))
    src = crate/"src"
    work = (oracle/"frames.in").read_text()
    work += between((src/"encode.rs").read_text(), "pub(super) enum Work", "/// Returns a valid 16-byte")
    work += between((src/"ffi/borrowed.rs").read_text(), "fn check_presentation", "impl Target {")
    main = (here.parent/"oracle/compare.in").read_text()
    # Buffer Debug formatting of long command loans before writing a row.
    main = main.replace("writeln!(std::fs::OpenOptions::new()", "writeln!(std::io::BufWriter::new(std::fs::OpenOptions::new()")
    main = main.replace('.unwrap()).unwrap(),', '.unwrap()).unwrap()),')
    main += '''
#[path="support/generated_frames.rs"] mod generated_frames;
#[path="../src/gv_work.rs"] mod work;
'''
    flags = ["--extern", f"bridge={s}/libbridge.rlib"]
    if bench:
        work += (oracle/"bench.in").read_text()
    else:
        main += '''
#[path="support/fixtures.rs"] mod fixtures;
#[path="support/device_frames.rs"] mod device_frames;
#[path="support/draw_states.rs"] mod draw_states;
#[path="../src/gv_queue.rs"] mod queue;
#[path="../../measurements/canvas.rs"] mod canvas;
#[path="../../painter/tests/support/scenes.rs"] mod scenes;
'''
        work += (oracle/"adapter/validate.in").read_text() + (oracle/"inputs.in").read_text()
        corpus = (crate/"tests/support/corpus.rs").read_text()
        bake_source = (crate/"tests/support/bake_corpus.rs").read_text()
        work += (oracle/"scenes.in").read_text()
        work += """
struct ProfileInput { transient_attachments: bool }
fn compute_frame(transient_attachments: bool) -> Frame {
    let profile = ProfileInput { transient_attachments };
"""
        work += between(bake_source, "    let compute_wgsl =", "    generated.push_str(\"pub(super) fn baked_compute")
        work += "    let wgsl = compute_wgsl;\n"
        work += between(corpus, "    let push = |buf:", "    let vk_frame = rewrite")
        work += "    frame\n}\nfn steady_frame(draws:u32) -> Frame {\n    use exact_gpu_ring_fixture::case;\n"
        work += between(corpus, "        let mut frame = case(1, 16, draws);", "        d.reset_counters();")
        work += "    frame\n}\n"
        queue = (here.parent/"queue/oracle/queue.in").read_text().split("#[test]")[0]
        queue += "\nimpl Queue {\n"
        queue += between((src/"lib.rs").read_text(), "    fn reap(", "    fn complete_front(")
        queue += between((src/"generation.rs").read_text(), "    pub(super) fn publish_faults", "\n}\n\n/// Retries")
        queue += "\n}\n" + (oracle/"adapter/queue.in").read_text()
        (src/"gv_queue.rs").write_text(queue)
        # The stock dev dependency on the fixture crate is target gated.
        packages = ["exact-gpu-web-fixture", "exact-gpu-ring-fixture", "exact-gpu-painter", "exact-gpu-manifest"]
        targets = [arg for pkg in packages for arg in ("-p", pkg)]
        out = g.run(["cargo", "build", *cargo, "--release", *targets, "--message-format=json"], "fixtures")
        if platform.system() not in ("Linux", "Windows"):
            for pkg in packages:
                name = pkg.replace("-", "_")
                library, = [path for a in map(json.loads, out.splitlines())
                            if a.get("target", {}).get("name") == name
                            for path in a["filenames"] if path.endswith(".rlib")]
                flags.extend(["--extern", f"{name}={library}", "-L", f"dependency={Path(library).parent}"])
    (src/"gv_work.rs").write_text(work)
    (crate/"tests/gv_corpus.rs").write_text(main)
    out = g.run(["cargo", "rustc", *cargo, "--release", "-p", "exact-gpu-vulkan",
                 "--test", "gv_corpus", "--message-format=json", "--", *flags], "cargo")
    binary, = [a["executable"] for a in map(json.loads, out.splitlines())
               if a.get("executable") and a["target"]["name"] == "gv_corpus"]
    return [binary, "--test-threads=1", "--nocapture"]


def measure(args, data):
    out = g.run(args+["bench_work"], "bench")
    print(out)
    data["paired_ns"] = [json.loads(x) for x in re.findall(r"paired (\[.*?\])", out)]
    data["frames_commandsBytes_loanBytes"] = list(map(int, re.search(r"storage (\d+) (\d+) (\d+)", out).groups()))
    assert len(data["paired_ns"]) >= 10
    data["commands"] = g.commands
    (here/"bench.json").write_text(json.dumps(data, indent=2)+"\n")


def native(args, entries):
    for name in entries:
        log = "skip-"+name
        g.run(args+["--exact", "work::boundary"], log, (101,), {"GV_BYPASS":name})
        assert "differential "+name in (s/(log+".log")).read_text()
    capture = s/"capture"
    calls = s/"called"
    capture.unlink(missing_ok=True)
    calls.unlink(missing_ok=True)
    out = g.run(args, "generated", env={"GV_CAPTURE":str(capture), "GV_CALLED":str(calls)})
    counts = {}
    keys = "sequences frames commands arena_bytes refusals texture_reads kinds max_loan_bytes".split()
    for name, row in re.findall(r"counts (\w+) ([0-9 ]+)", out):
        assert name not in counts and len(row.split()) == len(keys)
        counts[name] = dict(zip(keys, map(int, row.split())))
    assert set(counts) == {"boundary","fixtures","generated","variants","draw_states","bake",
                           "keyed_fixtures","steady","restricted","gallery","compute"}
    assert "0 failed" in out
    return dict(gallery_scenes=int(re.search(r"gallery_scenes (\d+)", out)[1]),
                combined_kinds=int(re.search(r"combined_kinds (\d+)", out)[1]),
                campaigns=counts, bypasses_refused=entries,
                fixture_expected_bytes=int(re.search(r"expected_bytes (\d+)", out)[1]),
                tests=int(re.search(r"test result: ok. (\d+) passed", out)[1]))


def bake():
    g.run(["cargo", "check", *cargo, "-p", "exact-gpu-vulkan", "--features", "corpus"], "bake", (0,101))
    if not g.commands[-1]["exit"]:
        return dict(compiled=True)
    reason = "provide the pinned validator with EXACT_SPIRV_VAL"
    log = (s/"bake.log").read_text()
    assert reason in log and "bake_corpus.rs:37:32" in log
    return dict(blocked=reason, location="tests/support/bake_corpus.rs:37:32")


version = g.run([g.laser, "--version"], "compiler")
data = dict(compiler=re.search(r"git=([0-9a-f]+)", version)[1], exact3=os.environ["EXACT3_PIN"],
            host=platform.system()+" "+platform.machine(),
            rustc=g.run(["rustc", "--version"], "rustc").strip())
assert data["compiler"] == os.environ["K_PIN"]
data["lean"], entries = build(g, here, bench)
args = stage()
if bench:
    measure(args, data)
else:
    data["native"] = native(args, entries)
    data["shader_bake"] = bake()
    data["replay"] = replay(g, here, s/"capture")
    data["commands"] = g.commands
    (here/"evidence.json").write_text(json.dumps(data, indent=2)+"\n")
