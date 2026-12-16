"""Apply both adapters to one disposable checkout and one K archive."""
from pathlib import Path
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys

from adapter import overlay


def install_selection(tool):
    adapter = Path("selection/oracle/adapter")
    # Replace only the ported functions. The original private test
    # modules and inline assertions remain in their source locations.
    for shim, rust in [("queries.rs", "selection.rs"), ("canvas.rs", "selection/canvas.rs")]:
        target = tool / "src" / rust
        original = source = target.read_text()
        functions = (adapter / shim).read_text().strip()
        if shim == "canvas.rs":
            unused = "use super::{literal_string, scene_table};\n"
            assert source.startswith(unused)
            source = source[len(unused):]
            functions += "\n\n" + (adapter / "canvas_live.rs").read_text().strip()
            source += "\n" + (adapter / "draw.rs").read_text()
        for body in functions.split("\n\n"):
            signature = re.match(r"(?:pub(?:\(crate\))? )?fn \w+\(", body)[0]
            start = source.index(signature)
            end = source.index("\n}", start) + 2
            source = source[:start] + body + source[end:]
        if shim == "queries.rs":
            # The linked implementation gets every key byte from K.
            a = source.index("macro_rules! presenter {")
            b = source.index("mod canvas;", a)
            source = source[:a] + source[b:]
            source = source.replace('include!("../../link_table.rs");\n', '')
            # Two unchanged Rust tests feed NAMES to emit. Generate only
            # their input list, in a test-only module outside production.
            fixture = original[original.index("macro_rules! names {"):original.index("mod canvas;")]
            fixture = fixture.replace("const NAMES:", "pub(super) const NAMES:")
            fixture = re.sub(r"        const PRESENTERS:.*\n", "", fixture)
            assert "presenter" not in fixture and "PRESENTERS" not in fixture
            (tool / "src/selection/at_test_inputs.rs").write_text(
                'include!("../../../link_table.rs");\n' + fixture)
            source += "\n#[cfg(test)] mod at_test_inputs;\n#[cfg(test)] use at_test_inputs::NAMES;\n"
            # These internal helpers are subsumed by their K callers.
            # Leave no Rust fallback in the disposable linked crate.
            for name in ("selects_style", "native_kind", "scene_table", "has_reorder_handle",
                         "ancestor_nodes", "accessibility_rows", "names_role", "native_style_group"):
                a = source.index("\nfn " + name + "(") + 1
                b = source.index("\n}", a) + 2
                while a > 1 and source[:a].splitlines()[-1].startswith("///"):
                    a = source.rindex("\n", 0, a-1) + 1
                source = source[:a] + source[b:]
            a=source.index("    pub(crate) fn for_envelope(",source.index("impl OriginCollection {"))
            b=source.index("\n}",a)
            source=source[:a]+(adapter/"origin_impl.rs").read_text()+source[b:]
            source+="\n"+(adapter/"origin.rs").read_text()
            source += "\nmod at_views;\n"
            for before, after in [
                ("opener(ClockEntries::for_plan(opened))","opener(ClockEntries::from_bits(clock_entries(opened) as u8))"),
            ]:
                assert source.count(before)==1
                source=source.replace(before,after)
            for name, arguments in [("required_plan_links", "plan, None"),
                                    ("required_collection_links", "opened.plan(), Some(opened)")]:
                start = source.index("{", source.index("pub(crate) fn "+name+"("))
                end = source.index("\n}",start)
                source = source[:start+1] + "\n    typed_links("+arguments+")" + source[end:]
            for unit in ("conflicts", "glyph", "handles", "blur", "typed", "svg", "link_value"):
                source += "\n" + (adapter / (unit + ".rs")).read_text()
            a = source.index("pub(crate) fn style_refusals_for_product(")
            b = source.index("\n}",a)+2
            source = source[:a] + (adapter / "rulings.rs").read_text() + source[b:]
            from selection_audit import audit
            record = audit(original, source)
            (overlay.work / "joined/selection-bodies.json").write_text(
                json.dumps(record, indent=2) + "\n")
        target.write_text(source)
    # Keep the provider unmodified. Only the disposable adapter switches
    # from the reference Plan::each_code to the K plan provider.
    fixture = tool / "examples/at_core_tables.in"
    original = fixture.read_text()
    scan = "plan.each_code(&mut |c| p.extend([c.offset, c.len]));"
    assert original.count(scan) == 1
    projection = """let (counts, columns) = super::code_columns(plan);
        let first = p.len();
        p.resize(first + columns.len(), 0);
        let total = crate::at_bridge::at_selection_code_pairs(
            &counts, &columns, &mut p[first..]).expect("K code pairs");
        assert_eq!(total as usize, columns.len());"""
    fixture.write_text(original.replace(scan, projection))
    for name, filename in [("fields.rs","fields.rs"), ("views.rs","at_views.rs")]:
        shutil.copyfile(adapter / name, tool / "src/selection" / filename)


def check():
    folder = overlay.work / "joined"
    subprocess.run([sys.executable, "-B", "oracle/workspace.py"], check=True)
    shutil.copyfile(folder / "abi/apple_join.rs", folder / "abi/apple_tool.rs")
    previous = os.environ["AT_WORK"]
    os.environ["AT_WORK"] = str(folder)
    try:
        overlay.install(folder)
        install_selection(overlay.tool)
        # The diagnostics subgraph also uses this driver with a smaller
        # archive. Only the full graph exports the store operations.
        store = None
        if "pub fn at_store_prune(" in (folder/"abi/apple_join.rs").read_text():
            spec = importlib.util.spec_from_file_location("store_overlay", "catalogue/oracle/store_overlay.py")
            store = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(store)
            store.install(overlay.work, folder, joined=True)
        spec = importlib.util.spec_from_file_location("field_probe", "selection/oracle/adapter/probe.py")
        probe = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(probe)
        traces = probe.verify()
        (folder / "field-probe.json").write_text(json.dumps(traces, indent=2)+"\n")
        results = [
            overlay.test("exact-apple-tool", ["selection::", "build::swift_hooks::"], "joined/tool.log"),
            overlay.test("exact-macos", [], "joined/macos.log"),
            overlay.test("exact-apple-tool", ["build::account_origin::tests::"], "joined/accounts.log"),
            overlay.test("exact-apple-tool", ["--exact", "tests::plain_label_styles_agree_in_per_app_and_stamped_hosts"], "joined/label.log"),
            overlay.test("exact-apple-tool", [
                "the_origin_registry_selects_",
                "a_timer_without_an_elapsed_read_selects_the_clocked_opener",
                "origin_registry_selects_only_the_envelope_and_order_the_product_uses",
                "the_apple_origin_selection_is_the_one_the_native_hosts_emit",
                "a_selection_that_disagrees_with_the_plan_is_refused_by_name_before_linking",
            ], "joined/origin.log"),
        ]
        if store is not None:
            results.extend(store.check(joined=True))
    finally:
        os.environ["AT_WORK"] = previous
    return results

if __name__=="__main__":
    stats = check()
    (overlay.work / "joined/results.json").write_text(json.dumps(stats,indent=2)+"\n")
    raise SystemExit(int(any(row["exit"] for row in stats)))
