"""Bypass selected production bodies. Never change the portable test tree."""
import re
from pathlib import Path

from driver import compile_test


def replace(text, first, last, name):
    start = text.index(first)
    end = text.index(last, start)
    return text[:start] + (Path("oracle/adapter") / (name + ".rs")).read_text() + text[end:]


ENTRIES = ["gv_present_acquire", "gv_present_extent", "gv_present_queued",
           "gv_queue_faults", "gv_walk_gate"]


def install(g, skip=None):
    src = g.S / "gpu/vulkan/src"
    original = g.rust / "gpu/vulkan/src"
    gen = (original / "generation.rs").read_text()
    if skip != "gv_walk_gate":
        gen = replace(gen, "        if self.loss.is_none()", "        self.close_generation", "gate")
    if skip != "gv_queue_faults":
        gen = replace(gen, "        while self\n            .faults", "    }\n}", "faults")
    (src / "generation.rs").write_text(gen)
    s = (original / "present.rs").read_text()
    if skip != "gv_present_queued":
        s = s[:s.index("fn queued(")] + s[s.index("/// The native timeout"):]
    if skip != "gv_present_acquire":
        s = replace(s, "        if let Some((slot, index)) = self.pending", "    }\n\n    fn touched", "acquire")
    if skip != "gv_present_queued":
        s = replace(s, "            let enqueued = queued(result)", "                // The image is still", "queued")
    old = "if size.width == 0 || size.height == 0 {"
    assert s.count(old) == 1
    if skip != "gv_present_extent":
        s = s.replace(old, """if bridge::gv_present_extent(&mut [size.width as u64, size.height as u64]).unwrap() == 0 {""")
    (src / "present.rs").write_text(s)
    installed = sorted(set(re.findall(r"bridge::(gv_\w+)", gen + s)))
    assert installed == [entry for entry in ENTRIES if entry != skip]


def require_calls(path):
    seen = path.read_text().splitlines()
    assert sorted(set(seen)) == ENTRIES, sorted(set(ENTRIES) - set(seen))
    return {name: seen.count(name) for name in ENTRIES}


def fallback_controls(g, calls):
    # A correct Rust fallback passes the original assertions. Independent
    # runtime evidence must reject the missing call in each such binary.
    refused = []
    for name in ENTRIES:
        install(g, skip=name)
        binary = compile_test(g, "presentation", "fallback-build-" + name)
        calls.unlink(missing_ok=True)
        log = g.run([binary, "--test-threads=1"], "fallback-" + name, env={"GV_WALK_CALLS": str(calls)})
        assert "0 failed" in log
        try:
            require_calls(calls)
        except AssertionError as error:
            assert error.args == ([name],), error
            refused.append(name)
        else:
            raise AssertionError("undetected Rust fallback for " + name)
    install(g)
    return refused


def limits(g, mode):
    crate = g.S / "gpu/vulkan"
    tests = crate / "tests"
    source = (crate / "src/present.rs").read_text()
    acquire = source[source.index("    fn acquire("):source.index("    fn touched(")]
    shim = Path("../present/oracle/acquire.in").read_text().split("#[test]")[0]
    body = (tests / "presentation.rs").read_text() + Path("oracle/limits.rs").read_text()
    body += "\nmod slots {\n" + shim + "impl Swapchain {\n" + acquire + "}\n"
    body += Path("oracle/slots.rs").read_text() + "}\n"
    (tests / "gv_limits.rs").write_text(body)
    binary = compile_test(g, "gv_limits", "limits-build-" + mode)
    log = g.run([binary, "walk_limit_", "--test-threads=1"], "limits-" + mode)
    cases = sorted(re.findall(r"^test (.*?) \.\.\. ok$", log, re.M))
    assert cases == ["slots::walk_limit_slots", "walk_limit_faults", "walk_limit_recovery"]
    return cases


def run(g):
    args = ["cargo", "test", "--offline", "--locked", "--release", "--manifest-path",
            g.rust / "gpu/Cargo.toml", "-p", "exact-gpu-vulkan"]
    stock = g.run(args + ["--test", "presentation", "--", "--test-threads=1"], "stock")
    native = g.run(args + ["--lib", "--features", "surface-tests", "--", "--list"], "physical-list")
    tests = g.S / "gpu/vulkan/tests"
    for path in ("presentation.rs", "presentation/driver.rs", "support/presentation_model.rs",
                 "support/presentation_alphabet.rs", "support/presentation_walk.rs",
                 "support/presentation_witnesses.rs"):
        assert (tests/path).read_bytes() == (g.rust/"gpu/vulkan/tests"/path).read_bytes()
    cases = limits(g, "stock")
    install(g)
    assert limits(g, "overlay") == cases
    binary = compile_test(g, "presentation", "overlay-build")
    calls = g.S / "overlay-calls"
    calls.unlink(missing_ok=True)
    log = g.run([binary, "--test-threads=1"], "overlay", env={"GV_WALK_CALLS": str(calls)})
    names = lambda s: sorted(re.findall(r"^test (.*?) \.\.\. ok$", s, re.M))
    assert names(stock) == names(log) and names(stock)
    counts = require_calls(calls)
    for name in ENTRIES:
        g.run([binary, "--exact", "blocking_presentation_sample", "--nocapture"],
              "overlay-wrong-" + name, (101,), {"GV_WALK_WRONG": name})
        assert "blocking_presentation_sample ... FAILED" in (g.S / ("overlay-wrong-" + name + ".log")).read_text()
    return dict(tests=names(log), limits=cases, calls=counts, corruptions_refused=ENTRIES,
                fallbacks_refused=fallback_controls(g, g.S / "fallback-calls"),
                physical_discovered=len(re.findall(r"^surfaces::walk::.*: test$", native, re.M)))
