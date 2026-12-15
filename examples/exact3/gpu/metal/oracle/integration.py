"""Overlay only the selected production modules in a fresh GPU workspace."""
from pathlib import Path
import re
import shutil


def adapters():
    import importlib.util
    from join import groups
    for row, folder in groups():
        module = folder / "oracle/overlay.py"
        if module.is_file():
            spec = importlib.util.spec_from_file_location("gm_"+folder.name+"_overlay",module)
            adapter = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(adapter)
            yield adapter


def overlay(tree, modules):
    metal = tree / "metal"
    for path in Path("oracle/adapter").glob("*.rs"):
        dst = metal / "src" / path.name
        if path.name == "probe.rs":
            dst = metal / "src/ffi/timestamps.rs"
            host = dst.read_text()
            start = host.index("pub(crate) fn timestamp_counter_set(")
            end = host.index("pub(crate) fn sample_timestamps(")
            fmt = 'format!("Metal counter sample buffer: {}", error_text(Some(&e)))'
            assert host.count(fmt) == 1
            host = host.replace(fmt,"buffer_error(&error_text(Some(&e)))")
            dst.write_text(host[:start] + path.read_text() + "\n" + host[end:])
        elif path.name == "resolve.rs":
            dst = metal / "src/ffi/timestamps.rs"
            dst.write_text(dst.read_text().split("pub(crate) fn resolve_timestamps(")[0] + path.read_text())
        elif path.name == "memory.rs":
            dst.write_text(dst.read_text().split("fn object(")[0] + path.read_text())
        else:
            shutil.copyfile(path, dst)
    for group in adapters():
        group.overlay(tree)
    link(tree,modules)


def link(tree, modules):
    script = tree / "metal/build.rs"
    links = ['    println!("cargo:rustc-link-search=native={}", env!("GM_WORK"));']
    for name in modules:
        links += [f'    println!("cargo:rustc-link-lib=static=gm_{name}");',
                  f'    println!("cargo:rerun-if-changed={{}}/libgm_{name}.a", env!("GM_WORK"));']
    script.write_text(script.read_text().replace("fn main() {","fn main() {\n"+"\n".join(links)))


def counts(output):
    parts = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored", output)
    assert parts and "test result: FAILED" not in output
    return dict(zip(["passed","failed","ignored"],[sum(map(int, ns)) for ns in zip(*parts)]))


def integrate(tree, modules, cargo, run, only=False):
    overlay(tree, modules)
    args = ["--lib","ffi::presentation_tests"] if only else ["--no-fail-fast"]
    metal = run(cargo(tree, *args), "metal.log")
    results = {"metal":counts(metal)}
    assert "ffi::presentation_tests::late_handlers_keep_arrival_order_and_cannot_answer_twice ... ok" in metal
    if not only:
        painter = run(["cargo","test","--offline","--locked","--manifest-path",tree/"Cargo.toml",
                       "-p","exact-gpu-painter","--no-fail-fast"], "painter.log")
        assert "real_metal_memory_with_glyphs_blur_and_two_active_slots_stays_within_12_mib ... ok" in painter
        results["painter"] = counts(painter)
    return results


def bypass(tree, cargo, run):
    # Fail the same upstream assertions with the adapter returning before K.
    base = tree / "metal/src"
    edits = [
        ("feedback", "move |seconds| {", "return;"),
        ("memory", "fn memory(&self) -> MetalMemory {", "return MetalMemory::default();"),
        ("timestamps", "let ns = ticks::gm_convert_ticks", "return None;"),
        ("timestamps", "let count = k::gm_timestamp_count", "return vec![ReplyBody::PassTime {pass: 0, nanos: None}];"),
    ]
    original = {}
    try:
        for file, anchor, bypass in edits:
            p = base / (file + ".rs")
            text = p.read_text()
            original.setdefault(p, text)
            assert text.count(anchor) == 1
            changed = anchor + bypass if anchor.endswith("{") else bypass + anchor
            p.write_text(text.replace(anchor,changed))
        names = [
            "late_handlers_keep_arrival_order_and_cannot_answer_twice",
            "steady_indexed_indirect_frames_make_zero_allocations",
            "timestamp_tick_conversion_rejects_error_value_and_degenerate_calibration",
            "seeded_metal_timestamp_queries_emit_some_nanos_and_survive_recovery",
        ]
        log = run(cargo(tree,"--no-fail-fast","--lib","--test","indexed_indirect","--",*names),
                  "bypass.log", expected_failure=True)
        for name in names:
            assert name+" ... FAILED" in log, name
    finally:
        for p,text in original.items():
            p.write_text(text)
    # Run this control separately so that a broken finish cannot mask a
    # skipped counter-range decode on the same submission.
    host = base / "ffi/timestamps.rs"
    src = host.read_text()
    anchor = "if !k::gm_counter_range"
    assert src.count(anchor) == 1
    name = "indexed_indirect_with_timestamps_keeps_pass_time_and_skips_clamp_encoder"
    try:
        host.write_text(src.replace(anchor, "return None; " + anchor))
        log = run(cargo(tree, "--test", "indexed_indirect", name), "bypass-counter.log",
                  expected_failure=True)
        assert name+" ... FAILED" in log and "render pass must report real GPU timestamp nanos" in log
    finally:
        host.write_text(src)
    # Skip lookup only when opening the timestamp owner. Bypassing it
    # during capability detection would cause the upstream test to skip.
    host = base / "timestamps.rs"
    src = host.read_text()
    anchor = "let set = ffi::timestamp_counter_set(raw);"
    assert src.count(anchor) == 1
    try:
        host.write_text(src.replace(anchor, "let set = None;"))
        log = run(cargo(tree, "--test", "indexed_indirect", name), "bypass-probe.log",
                  expected_failure=True)
        assert name+" ... FAILED" in log and "Metal timestamp counter set unavailable" in log
        names.extend([name, "probe: " + name])
    finally:
        host.write_text(src)
    for group in adapters():
        names.extend(group.bypass(tree, cargo, run))
    return names
