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
    adapters_dir = Path("oracle/adapter")
    timestamp_parts = ("probe.rs", "requests.rs", "resolve.rs")
    timestamp_host = metal / "src/ffi/timestamps.rs"
    timestamp_host.write_text("#![allow(unsafe_code)]\nuse super::*;\n" +
                              "\n".join((adapters_dir / f).read_text() for f in timestamp_parts))
    for path in adapters_dir.glob("*.rs"):
        if path.name in timestamp_parts:
            continue
        dst = metal / "src" / path.name
        if path.name == "memory.rs":
            dst.write_text(dst.read_text().split("fn object(")[0] + path.read_text())
        else:
            shutil.copyfile(path, dst)
    for group in adapters():
        group.overlay(tree)
    from presentations import install
    install(tree)
    install_pending(tree)
    link(tree,modules)


def install_pending(tree):
    # All three owners must change together. A binding keeps the original
    # surface slot alive even after the executor moves to another layer.
    from overlay_tools import replace

    surface = tree/"metal/src/surface.rs"
    executor = tree/"metal/src/frame_executor.rs"
    pacing = tree/"metal/src/pacing.rs"
    replace(pacing, "let update = pending.update;\n                s.source = surface::NextDrawable::Paced(pending);",
            "let (held, update) = PendingLoan::for_frame(pending);\n                s.source = surface::NextDrawable::Paced(held);")
    replace(surface, "Paced(pacing::Pending),", "Paced(pacing::PendingLoan),")
    replace(surface, "fits=pending.matches(pixels)?;",
            "fits=pacing::Pending::matches_drawable(pending.drawable.as_ref(), pixels)?;")
    replace(surface, "let NextDrawable::Paced(pending)=old", "let NextDrawable::Paced(mut held)=old")
    replace(surface, "shared.put_back(pending,true);", "shared.put_back(held.take().unwrap(),true);")
    replace(surface, "Option<pacing::Pending>", "pacing::PendingLoan", 2)
    replace(surface, "self.held(Option::take).flatten()", "self.take_held()", 2)
    replace(surface, "    /// Runs `f` on the update", """    pub(super) fn take_held(&self) -> Option<pacing::Pending> {
        self.held(pacing::PendingLoan::take).flatten()
    }
    /// Runs `f` on the update""")
    replace(surface, "slot.as_ref().map(|p| p.drawable.as_ref().map(|d| d.0.clone()))",
            "slot.with_update(|drawable| drawable.map(|d| d.0.clone()))")
    replace(surface, "slot.as_ref().map(|p| p.matches(pixels).unwrap_or(false))",
            "slot.with_update(|d| pacing::Pending::matches_drawable(d, pixels).unwrap_or(false))")
    replace(executor, "Arc<Mutex<Option<pacing::Pending>>>", "surface::ExecutorSlot", 2)
    replace(executor, "        Arc, Mutex,", "        Arc,")
    replace(executor, "struct PacedSource {", """fn hold_update(slot: &surface::ExecutorSlot, pending: pacing::Pending) -> surface::ExecutorSlot {
    // A native release can reenter the layer. End the loan before drop.
    let old = slot.lock().unwrap_or_else(|e| e.into_inner()).replace(pending);
    drop(old);
    slot.clone()
}

struct PacedSource {""")
    replace(executor, """                    let handoff=self.source.as_ref().unwrap().executor_pending.clone();
                    let old=handoff.lock().unwrap_or_else(|e|e.into_inner()).replace(pending);
                    drop(old);""",
            "                    let handoff=hold_update(&self.source.as_ref().unwrap().executor_pending, pending);")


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
    names.extend(binding_controls(tree, cargo, run))
    for group in adapters():
        names.extend(group.bypass(tree, cargo, run))
    return names


def binding_controls(tree, cargo, run):
    from overlay_tools import replace

    src = tree/"metal/src"
    executor = src/"frame_executor.rs"
    original = executor.read_text()
    name = "gm_binding_round_trip"
    checks = [
        ("direct", src/"pacing.rs", "        let mut cell = Self::default();",
         "        return (Self::default(), pending.update);", "direct handoff must retain its row"),
        ("publish", executor, "    let old = slot.lock()", "    return slot.clone();",
         "handoff must publish the update"),
        ("drop", executor, "            let unused = slot.lock()", "            return;",
         "unused binding must return the update"),
        ("submit", src/"surface.rs", "        drop(self.take_held());", "        return;",
         "submission must consume the update"),
        ("borrow", src/"pacing.rs", "        self.is_some().then(|| read(", "        return None;",
         "an occupied tick can lack a drawable"),
    ]
    refused = []
    try:
        executor.write_text(original + "\n" + Path("oracle/binding_probe.rs").read_text())
        output = run(cargo(tree, "--lib", name), "binding-baseline.log")
        assert name+" ... ok" in output
        for action, path, anchor, skip, reason in checks:
            before = path.read_text()
            try:
                replace(path, anchor, skip+"\n"+anchor)
                output = run(cargo(tree, "--lib", name), f"binding-{action}-skip.log", expected_failure=True)
                assert name+" ... FAILED" in output and reason in output, action
                refused.append("binding: "+action)
            finally:
                path.write_text(before)
    finally:
        executor.write_text(original)
    return refused
