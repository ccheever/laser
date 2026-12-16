"""Compile unmodified test inputs from the pin, then compare against existing K owners."""
import csv
import json
import os
from pathlib import Path
import platform
import re
import shutil
import statistics
import sys

from build import build
from replay import replay

here = Path.cwd()
sys.path.insert(0, str(here.parent/"oracle"))
bench = sys.argv[1:] == ["bench"]
fixed = sys.argv[1:] == ["replay"]
if fixed:
    os.environ.setdefault("RUST_TREE", str(Path(os.environ["S"])/"unused"))
if bench or fixed:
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


def coverage():
    with (here/"coverage.csv").open() as stream:
        rows = list(csv.DictReader(stream))
    names = {"fixtures", "generated_frames", "corpus", "generated", "bake_corpus"}
    expected = {"gpu/vulkan/tests/support/"+name+".rs" for name in names}
    expected.add("gpu/vulkan/build.rs")
    assert len(rows) == len(expected) and {row["rust_path"] for row in rows} == expected
    for row in rows:
        path = g.rust/row["rust_path"]
        assert int(row["rust_lines"]) == path.read_bytes().count(b"\n"), path
        claim = ("replayed", "2") if path.stem in {"fixtures", "generated_frames"} else ("untouched", "0")
        assert (row["status"], row["rung"]) == claim, path
    return {row["rust_path"]:int(row["rust_lines"]) for row in rows}


def stage(entries):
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
        work += (oracle/"limits.in").read_text()
        corpus = (crate/"tests/support/corpus.rs").read_text()
        bake_source = (crate/"tests/support/bake_corpus.rs").read_text()
        work += (oracle/"adapter/keys.in").read_text() + (oracle/"scenes.in").read_text()
        main += "\nuse exact_gpu_device::ReplyBody;\nmod ordering { use super::*;\n"
        main += between(corpus, "#[derive(Default)]\npub(super) struct Order", "pub(super) fn replay(")
        main += "}\nuse ordering::Order;\n"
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
        used = set(re.findall(r"(?:bridge::|compare!\(\s*)((?:gv|gd|gm)_\w+)", work+queue))
        assert used == set(entries), (used, entries)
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
    data["workload"] = "128 passes over all frames of seeds 0..127"
    data["columns"] = ["rust", "prepacked_k", "fresh_loan_k", "reused_loan_k", "rust_repeat"]
    storage = list(map(int, re.search(r"storage (\d+) (\d+) (\d+) (\d+)", out).groups()))
    data["storage"] = dict(zip(["frames", "typed_bytes", "prepacked_bytes", "reused_bytes"], storage))
    assert len(data["paired_ns"]) == 12
    data["ratios_to_rust"] = {}
    for i, name in enumerate(data["columns"][1:], 1):
        ratios = [pair[i]/pair[0] for pair in data["paired_ns"]]
        data["ratios_to_rust"][name] = dict(median=statistics.median(ratios), low=min(ratios), high=max(ratios))
    data["commands"] = g.commands
    (s/"bench.json").write_text(json.dumps(data, indent=2)+"\n")


def native(args, entries):
    for name in entries:
        log = "skip-"+name
        g.run(args+["--exact", "work::boundary"], log, (101,), {"GV_BYPASS":name})
        assert "differential "+name in (s/(log+".log")).read_text()
    capture = s/"capture"
    calls = s/"called"
    capture.unlink(missing_ok=True)
    calls.unlink(missing_ok=True)
    for path in (s/"shaders", s/"device"):
        path.unlink(missing_ok=True)
    out = g.run(args, "generated", env={"GV_CAPTURE":str(capture), "GV_CALLED":str(calls),
                "GV_SHADERS":str(s/"shaders"), "GV_DEVICE":str(s/"device")})
    counts = {}
    keys = "sequences frames commands arena_bytes refusals texture_reads kinds max_loan_bytes".split()
    for name, row in re.findall(r"counts (\w+) ([0-9 ]+)", out):
        assert name not in counts and len(row.split()) == len(keys)
        counts[name] = dict(zip(keys, map(int, row.split())))
    assert set(counts) == {"boundary","fixtures","generated","variants","draw_states","bake",
                           "keyed_fixtures","source_generated","steady","restricted","gallery","compute"}
    cases = set(calls.read_text().splitlines())
    assert cases and all(f"test {case} ... " in out for case in cases)
    assert "0 failed" in out
    return dict(precedence_checks=int(re.search(r"precedence_checks (\d+)", out)[1]),
                entries=len(entries), refused=len(entries),
                gallery_scenes=int(re.search(r"gallery_scenes (\d+)", out)[1]),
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
compiler = re.search(r"git=([0-9a-f]+)", version)[1]
assert compiler == os.environ["K_PIN"]
if fixed:
    build(g, here, bench=False, replay_only=True)
    print(json.dumps(replay(g, here, None), indent=2))
    raise SystemExit
data = dict(compiler=compiler, exact3=os.environ["EXACT3_PIN"],
            host=platform.system()+" "+platform.machine(),
            rustc=g.run(["rustc", "--version"], "rustc").strip())
data["lean"], entries = build(g, here, bench)
args = stage(entries)
if bench:
    measure(args, data)
else:
    data["rust_lines"] = coverage()
    data["native"] = native(args, entries)
    data["shader_bake"] = bake()
    data["replay"] = replay(g, here, s/"capture")
    counts = data["native"]["campaigns"].values()
    assert data["replay"]["calls"]["gv_commands_classify"] == sum(c["frames"] for c in counts)
    for op in ("gv_queue_reap", "gv_queue_faults"):
        assert data["replay"]["calls"][op] == 5 * sum(c["sequences"] for c in counts)
    stock = g.run(["cargo", "test", *cargo, "-p", "exact-gpu-vulkan", "--lib", "--", "--list"], "stock")
    data["integration"] = dict(stock_library_tests_listed=int(re.search(r"(\d+) tests?,", stock)[1]),
                               rung3=False, reason="Queue submit/poll unavailable. No driver or dependent evidence.")
    data["commands"] = g.commands
    (s/"evidence.json").write_text(json.dumps(data, indent=2)+"\n")
