"""Capture the actual Metal unit-test inputs in two additional scratch runs."""
import os
from pathlib import Path
import re
import shutil


def names():
    stock = Path(os.environ["RUST_TREE"], "gpu/metal/src/tests.rs").read_text()
    cases = re.findall(r"(?m)^#\[test\]\n(?:#\[.*\]\n)*fn (\w+)\(", stock)
    assert len(cases) == stock.count("#[test]") == len(set(cases)) == 17
    return cases


def capture(work, tree, cargo, run, mixed):
    role = "mixed" if mixed else "stock"
    dest = work / ("cases-" + role)
    if dest.exists():
        shutil.rmtree(dest)
    dest.mkdir()
    src = tree / "metal/src"
    assert (src / "tests.rs").read_bytes() == Path(os.environ["RUST_TREE"], "gpu/metal/src/tests.rs").read_bytes()
    lib, ticks = src / "lib.rs", src / "timestamps.rs"
    originals = {p:p.read_text() for p in (lib, ticks)}
    shutil.copyfile("oracle/cases.rs", src / "gm_cases.rs")
    try:
        text = originals[lib]
        for anchor, call in [
            ("fn submit(&mut self, id: SubmissionId, frame: &Frame) {", "gm_cases::frame(id, frame);"),
            ("let supported = probe_capabilities(&raw);", "gm_cases::caps(supported, requested);"),
        ]:
            assert text.count(anchor) == 1
            text = text.replace(anchor, anchor + "\n        #[cfg(test)] " + call)
        lib.write_text(text + "\n#[cfg(test)] mod gm_cases;\n")
        text = originals[ticks]
        at = text.index("{", text.index("pub(super) fn convert_ticks(")) + 1
        words = "c0,g0,c1,g1" if mixed else "cpu0,gpu0,cpu1,gpu1"
        ticks.write_text(text[:at] + f"\n    #[cfg(test)] crate::gm_cases::ticks(start,end,[{words}]);" + text[at:])
        if mixed:
            trace_bindings(work, src, originals)
        cases = names()
        args = cargo(tree, "--lib", "--", "--exact", "--test-threads=1", *["tests::"+n for n in cases])
        env = dict(os.environ, GM_CASES=str(dest))
        env.pop("EXACT_METAL_VALIDATED_CHILD", None)
        log = run(args, "cases-"+role+".log", env=env)
        for name in cases:
            assert re.search(r"(?m)^test tests::"+name+r"(?: - should panic)? \.\.\. ok$",log), name
        assert f"test result: ok. {len(cases)} passed;" in log
    finally:
        for p, text in originals.items():
            p.write_text(text)
        (src / "gm_cases.rs").unlink()
    return dest


def build_device(work, run):
    # The device provider publishes a single-file graph. Copy its production
    # order, exposing only the three existing functions used by this replay.
    parts = ("vendor/base/003/checksum vendor/base/003/radix schema types lifecycle pacing "
             "shader wire table commands bindings compute render errors validate recorder view "
             "javascript frames").split()
    source = "\n".join(Path("vendor/device", name+".lsrk").read_text() for name in parts)
    for name in ("gd_contains", "gd_decode", "gd_encode"):
        anchor = f"pub fn {name}("
        assert source.count(anchor)==1
        source = source.replace(anchor, "@export_abi\n"+anchor)
    entry = work / "case_device.lsrk"
    entry.write_text(source)
    run([os.environ["LASER"], "build", entry, "--release", "--lean", "--emit-abi",
         work/"case-abi", "--static-lib", work/"libcase_device.a"], "case-device-build.log")


def trace_bindings(work, src, originals):
    # Attach observers only to scratch copies, after successful native returns.
    abi = work / "case-bindings"
    abi.mkdir(exist_ok=True)
    for binding in (work / "abi").glob("*.rs"):
        source = binding.read_text()
        def instrument(match):
            code, name = match.group(0), match.group(1)
            end = "LaserError::from_status(st)?;"
            assert code.count(end) == 1, name
            return code.replace(end, end + f'\n    #[cfg(test)] crate::gm_cases::hit("{name}");')
        source = re.sub(r"(?ms)^pub fn (gm_\w+)\([^\n]+? -> Result<.*?^}", instrument, source)
        (abi / binding.name).write_text(source)
    for p in src.rglob("*.rs"):
        text = p.read_text()
        if 'env!("GM_WORK"), "/abi/' in text:
            originals.setdefault(p, text)
            p.write_text(text.replace('env!("GM_WORK"), "/abi/', 'env!("GM_WORK"), "/case-bindings/'))


def verify(work, run):
    import csv
    import filecmp
    import struct
    from collections import Counter
    table = list(csv.DictReader(Path("oracle/cases.tsv").read_text().splitlines(), delimiter="\t"))
    assert [r["case"] for r in table] == names()
    stock, mixed = work/"cases-stock", work/"cases-mixed"
    inputs, observed = [], {}
    for row in table:
        case, seed = row["case"], row["child"]
        # The parent tests both modes by launching the child under validation.
        key = case+"." if seed == "-" else "validated_draw_without_depth."+seed
        original, actual = stock/(key+".bin"), mixed/(key+".bin")
        assert filecmp.cmp(original, actual, shallow=False), case
        inputs.append(original)
        frames = commands = 0
        with original.open("rb") as stream:
            while header := stream.read(25):
                tag, _, count, size = struct.unpack("<BQQQ",header)
                if tag == 1:
                    frames += 1
                    commands += count
                stream.seek(size, 1)
        assert (frames,commands) == (int(row["frames"]),int(row["commands"])), case
        hits = Counter((mixed/(key+".calls")).read_text().splitlines())
        required = row["required"].split(",")
        assert all(hits[name] > 0 for name in required), (case, hits)
        if "gm_convert_ticks" in required:
            assert hits["gm_convert_ticks"] == 6
        if frames and seed != "nil":
            assert hits["gm_counts_since"] == frames, case
        observed[case] = {name:hits[name] for name in required}
    assert set(inputs) == set(stock.glob("*.bin"))
    assert {p.name for p in inputs} == {p.name for p in mixed.glob("*.bin")}
    build_device(work, run)
    runner = work/"case-verify"
    run(["rustc", "--edition=2024", "-O", "oracle/case_verify.rs", "-L", work,
         "-lstatic=case_device", "-lstatic=gm_joined", "-o", runner], "case-verify-build.log")
    result = run([runner,*inputs], "case-verify.log")
    frames, commands, size, probes, ticks = map(int,result.split())
    assert frames == sum(int(r["frames"]) for r in table)
    assert commands == sum(int(r["commands"]) for r in table)
    return dict(stock=len(table), mixed=len(observed), frames=frames, commands=commands,
                wire_bytes=size, capability_checks=probes, tick_inputs=ticks, completed_calls=observed)
