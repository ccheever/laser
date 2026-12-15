"""Only substitute the claimed bodies, preserving all pinned tests in scratch."""
from pathlib import Path
import os
import re
from workspace import prepare, scratch, src, here

adapter = here / "adapter"


def suite(run, workspace, package, integrated=False):
    args = ["cargo", "test", "--locked", "--offline", "-p", package]
    flags = {}
    if integrated:
        ext = f"--extern engine_k={scratch}/libengine_k.rlib -L native={scratch} -L dependency={scratch}"
        flags = dict(RUSTFLAGS=ext, RUSTDOCFLAGS=ext)
    log = run(*args, cwd=workspace, env=dict(os.environ, **flags))
    (workspace / f"{package}.log").write_text(log)
    rows = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored", log)
    assert rows
    return dict(zip(("passed", "ignored"), (sum(map(int, col)) for col in zip(*rows))))


def link(run):
    run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-c", "native/engine.c", "-o", "engine.o")
    run("llvm-ar", "rcsD", "libengine.a", "engine.o")
    run("rustc", "--crate-type=rlib", "--crate-name", "engine_k", "--edition=2021", "-O",
        "-L", "native=.", "-l", "static=engine", "native/engine.rs", "-o", "libengine_k.rlib")


def integrate(run):
    link(run)
    dest = prepare("integrated")
    engine = dest / "text/engine/src"
    g = engine / "grapheme.rs"
    original = g.read_text()
    tests = original[original.index("#[cfg(test)]"):]
    assert tests.count("#[test]") == 2
    g.write_text((adapter / "grapheme.rs").read_text() + "\n" + tests)
    w = engine / "work.rs"
    before = w.read_text()
    w.write_text(before[:before.index("    #[inline]")].replace("    steps: u8,", "    pub(crate) steps: u8,")
                 + (adapter / "work.rs").read_text() + before[before.index("\n}\n\npub(crate) async fn checkpoint"):])
    for f in (src / "text/engine/tests").rglob("*"):
        if f.is_file():
            assert f.read_bytes() == (dest / f.relative_to(src)).read_bytes()
    result = {}
    for package in ("exact-text", "exact-text-balance"):
        reference = suite(run, scratch / "stock", package)
        observed = suite(run, dest, package, True)
        assert reference == observed
        print(package, observed, flush=True)
        result[package] = observed
    return result
