"""Run the actual both.rs test bodies at a portable host boundary."""
import re
import runpy
from pathlib import Path


def suite(g):
    w, env = g["work"], g["env"]
    src = g["root"]/"game/native/pictures/tests"
    run = g["run"]
    e = g["evidence"]
    e["directory"] = runpy.run_path("oracle/directory.py")["build"](w, run, "test")
    env["DIRECTORY_ABI"] = str(w/"directory.rs")
    both = (src/"both.rs").read_text()
    raw = Path(env["TINY_PICTURE_SRC"]).read_text()
    for key, body in [
        ("PICTURE_FIELDS", raw[:raw.index("/// What differs")]),
        ("PICTURE_MESSAGE", raw[raw.index("/// Refuses a picture"):]),
    ]:
        path = w/(key+".rs")
        path.write_text(body)
        env[key] = str(path)

    # Keep all four #[test] functions intact. Retain the scratch guard,
    # comparison loop and failure aggregation. Replace only the graphics
    # and game setup in the two ignored tests with deterministic readbacks.
    support = both[both.index("fn own("):both.index("/// A game's window")]
    support = support.replace("fn own(", "fn original_own(", 1)
    compare = both[both.index("        let size = native.report"):both.index("/// Easel's assets")]
    setup = both[both.index("fn every_window("):both.index("    check(on_both(")]
    endings = both[both.index("    match failures.is_empty()"):]
    generated = Path("oracle/adapter/both.rs").read_text() + support + """
fn on_both(name: &str, ticks: [u64;3], seed: impl Fn(&mut [u8])) -> Result<usize,String> {
    for ticks in ticks {
        let what = format!("{name} after {ticks} ticks");
        let native = readback(name.as_bytes()[0], ticks);
        let reference = readback(name.as_bytes()[0], ticks);
""" + compare + setup + """
    for name in ["Belfry","the guide","Easel"] {
        check(on_both(name,ticks,seed));
    }
""" + endings
    tests = r"(?ms)^#\[test\].*?^\}"
    bodies = re.findall(tests, both)
    assert bodies and bodies == re.findall(tests, generated)
    suite = w/"both.rs"
    suite.write_text(generated)
    exe = w/"both"
    g["rustc"](suite, exe, flags=["--test","-l","static=directory"], link=True)
    names = {}
    for label, args, fault in [
        ("default", [], "BAD_DIRECTORY"),
        ("synthetic readbacks", ["--ignored"], "BAD_PIXELS"),
    ]:
        output = run(exe, *args)
        passed = g["tests"]("portable/both.rs "+label, output)
        cases = re.findall(r"^test (\w+) \.\.\. ok$", output, re.M)
        assert passed == len(cases) > 0
        names[label] = cases
        env[fault] = "1"
        try:
            refused = run(exe, *args, reject=True)
            assert any("test "+case+" ... FAILED" in refused for case in cases), refused
        finally:
            del env[fault]
    assert sorted(sum(names.values(), [])) == sorted(re.search(r"fn (\w+)", b)[1] for b in bodies)
    e["portable_tests"] = names
    e["platform_not_run"] = {"native and wgpu draws": names["synthetic readbacks"]}
    for path in ("window_loss.rs", "window_loss/schedules.rs"):
        text = (src/path).read_text()
        ignored = re.findall(r'#\[test\]\s*#\[ignore = "requires a Vulkan headless surface"\]\s*fn (\w+)', text)
        assert ignored and len(ignored) == text.count("#[test]")
        e["platform_not_run"][path] = ignored
