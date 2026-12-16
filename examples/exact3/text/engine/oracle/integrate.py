"""Only substitute the claimed bodies, preserving all pinned tests in scratch."""
from pathlib import Path
import os
import re
import hashlib
import retire
from workspace import prepare, scratch, src, here

adapter = here / "adapter"


def flags_for(only_engine):
    ext = f"--extern engine_k={scratch}/libengine_k.rlib --extern release_k={scratch}/librelease_k.rlib --extern scan_k={scratch}/libscan_k.rlib --extern paragraph_k={scratch}/libparagraph_k.rlib -L native={scratch} -L dependency={scratch}"
    if only_engine: ext = f"--extern engine_k={scratch}/libengine_k.rlib -L native={scratch} -L dependency={scratch}"
    return dict(RUSTFLAGS=ext, RUSTDOCFLAGS=ext)


def suite(run, workspace, package, integrated=False, hourly=False, only_engine=False):
    args = ["cargo", "test", "--locked", "--offline", "-p", package]
    if hourly:
        args.extend(["--release", "--test", "streaming_edits", "--test", "walk_and_tight"])
        if os.environ.get("EXACT_UCD_DIR"):
            root = Path(os.environ["EXACT_UCD_DIR"])
            assert root.is_absolute()
            for line in (src / "text/engine/tests/ucd.sha256").read_text().splitlines():
                digest, name = line.split()
                assert hashlib.sha256((root / name).read_bytes()).hexdigest() == digest
            args.extend(["--test", "unicode_conformance"])
        args.extend(["--", "--ignored"])
    flags = flags_for(only_engine) if integrated else {}
    log = run(*args, cwd=workspace, env=dict(os.environ, **flags))
    suffix = "-hourly" if hourly else ""
    (workspace / f"{package}{suffix}.log").write_text(log)
    rows = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored", log)
    assert rows
    names = sorted(re.findall(r"^test (\S+) \.\.\. (ok|ignored)", log, re.M))
    assert len(names) == sum(sum(map(int, row)) for row in rows)
    assert not any("te_record_" in name or "te_witness_native" in name for name,_ in names)
    if integrated:
        baseline = (scratch / "stock" / f"{package}{suffix}.log").read_text()
        assert names == sorted(re.findall(r"^test (\S+) \.\.\. (ok|ignored)", baseline, re.M))
    return dict(zip(("passed", "ignored"), (sum(map(int, col)) for col in zip(*rows))))


def link(run):
    retire.link(run)
    run("clang", "-std=c11", "-O3", "-ffp-contract=off", "-c", "native/engine.c", "-o", "engine.o")
    run("llvm-ar", "rcsD", "libengine.a", "engine.o")
    run("rustc", "--crate-type=rlib", "--crate-name", "engine_k", "--edition=2021", "-O",
        "-L", "native=.", "-l", "static=engine", "native/engine.rs", "-o", "libengine_k.rlib")


def stage(name):
    dest = prepare(name)
    engine = dest / "text/engine/src"
    import runpy
    runpy.run_path(str(here.parent / "flow/oracle/stage.py"))["stage"](engine)
    # Compose the lead's full-width cursor with flow's compact projection.
    items = engine / "items.rs"
    raw = items.read_text()
    begin = raw.index("    pub(crate) fn edges_at(")
    end = raw.index("\n}", begin)
    raw = raw[:begin] + (adapter / "edges.rs").read_text().rstrip() + raw[end:]
    assert raw.count("kind == 4 && flag != 0") == 1
    items.write_text(raw.replace("kind == 4 && flag != 0",
                                 "engine_k::te_inline_place(kind, flag != 0).unwrap()"))
    g = engine / "grapheme.rs"
    original = g.read_text()
    tests = original[original.index("#[cfg(test)]"):]
    assert tests.count("#[test]") == 2
    g.write_text((adapter / "grapheme.rs").read_text() + "\n" + tests)
    lb = engine / "linebreak.rs"
    original = lb.read_text()
    suffix = original[original.index("mod css;"):]
    assert suffix.count("#[test]") == 1
    lb.write_text((adapter / "linebreak.rs").read_text() + "\n" + suffix)
    raw = (src / "text/tables/src/gen_lb.rs").read_text()
    classes = raw.split("LINE_BREAK_VALUES,")[1].split(");")[0].split(",", 1)[1]
    (engine / "lb_classes.rs").write_text("static CLASSES: [C; 49] = [" + classes + "];\n")
    w = engine / "work.rs"
    before = w.read_text()
    w.write_text(before[:before.index("    #[inline]")].replace("    steps: u8,", "    pub(crate) steps: u8,")
                 + (adapter / "work.rs").read_text() + before[before.index("\n}\n\npub(crate) async fn checkpoint"):])
    w.write_text(w.read_text().split("/// The elements one charge")[0]
                 + (adapter / "collections.rs").read_text() + "\n" + (adapter / "scan.rs").read_text())
    from groups import sections
    for group in sections():
        runpy.run_path(str(here.parent / group / "oracle/stage.py"))["stage"](engine)
    for f in (src / "text/engine/tests").rglob("*"):
        if f.is_file():
            assert f.read_bytes() == (dest / f.relative_to(src)).read_bytes()
    return dest


def integrate(run):
    import runtime_calls
    runtime_calls.instrument()
    link(run)
    run("rustc", "--crate-type=rlib", "--crate-name", "scan_k", "--edition=2021", "-O",
        "-L", "native=.", "-l", "static=scan", "scan/scan.rs", "-o", "libscan_k.rlib")
    run("rustc", "--crate-type=rlib", "--crate-name", "paragraph_k", "--edition=2021", "-O",
        "-L", "native=.", "-l", "static=paragraph", "paragraph/paragraph.rs", "-o", "libparagraph_k.rlib")
    dest = stage("integrated")
    result = {}
    for package in ("exact-text", "exact-text-balance", "exact-text-typeset"):
        reference = suite(run, scratch / "stock", package)
        observed = suite(run, dest, package, True)
        assert reference == observed
        print(package, observed, flush=True)
        result[package] = observed
    result["hourly"] = hourly_suite(run, dest)
    return result


def hourly_suite(run, dest):
    reference = suite(run, scratch / "stock", "exact-text", hourly=True)
    observed = suite(run, dest, "exact-text", True, True)
    assert reference == observed
    assert observed["passed"] == (7 if os.environ.get("EXACT_UCD_DIR") else 3)
    print("hourly", observed, flush=True)
    return observed
