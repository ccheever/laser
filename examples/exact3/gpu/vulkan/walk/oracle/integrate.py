"""Bypass selected production bodies. Never change the portable test tree."""
import re
from pathlib import Path

from driver import compile_test


def replace(text, first, last, name):
    start = text.index(first)
    end = text.index(last, start)
    return text[:start] + (Path("oracle/adapter") / (name + ".rs")).read_text() + text[end:]


def install(g):
    src = g.S / "gpu/vulkan/src"
    original = g.rust / "gpu/vulkan/src"
    gen = (original / "generation.rs").read_text()
    gen = replace(gen, "        if self.loss.is_none()", "        self.close_generation", "gate")
    gen = replace(gen, "        while self\n            .faults", "    }\n}", "faults")
    (src / "generation.rs").write_text(gen)
    s = (original / "present.rs").read_text()
    s = s[:s.index("fn queued(")] + s[s.index("/// The native timeout"):]
    s = replace(s, "        if let Some((slot, index)) = self.pending", "    }\n\n    fn touched", "acquire")
    s = replace(s, "            let enqueued = queued(result)", "                // The image is still", "queued")
    old = "if size.width == 0 || size.height == 0 {"
    assert s.count(old) == 1
    s = s.replace(old, """if bridge::gv_present_extent(&mut [size.width as u64, size.height as u64]).unwrap() == 0 {""")
    (src / "present.rs").write_text(s)
    return sorted(set(re.findall(r"bridge::(gv_\w+)", gen + s)))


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
    entries = install(g)
    binary = compile_test(g, "presentation", "overlay-build")
    calls = g.S / "overlay-calls"
    calls.unlink(missing_ok=True)
    log = g.run([binary, "--test-threads=1"], "overlay", env={"GV_WALK_CALLS": str(calls)})
    names = lambda s: sorted(re.findall(r"^test (.*?) \.\.\. ok$", s, re.M))
    assert names(stock) == names(log) and names(stock)
    seen = calls.read_text().splitlines()
    assert sorted(set(seen)) == entries
    for name in entries:
        g.run([binary, "--exact", "blocking_presentation_sample", "--nocapture"],
              "overlay-wrong-" + name, (101,), {"GV_WALK_WRONG": name})
        assert "blocking_presentation_sample ... FAILED" in (g.S / ("overlay-wrong-" + name + ".log")).read_text()
    return dict(tests=names(log), calls={n:seen.count(n) for n in entries}, corruptions_refused=entries,
                physical_discovered=len(re.findall(r"^surfaces::walk::.*: test$", native, re.M)))
