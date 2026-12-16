"""Repeat the Rust harvest through each actual forwarding function, then bypass it."""
from pathlib import Path
import json
import os
import re
import subprocess
import tempfile
from adapter import bypass, overlay


def verify():
    parent = Path("selection/oracle").resolve()
    lib = Path(os.environ["AT_WORK"])
    examples = overlay.tool / "examples"
    import sys
    sys.path.insert(0, str(parent))
    from fixtures import scene_inputs, draw_inputs, worker_inputs, worker_calls, conflict_inputs
    with tempfile.TemporaryDirectory(dir=overlay.work) as tmp:
        scratch = Path(tmp)
        import origin_inputs
        origin_inputs.generate(overlay.tool,scratch,probe=True)
        scene_inputs(overlay.tool, scratch)
        draw_inputs(overlay.tool, scratch, probe=True)
        worker_inputs(overlay.tool, scratch, probe=True)
        conflict_inputs(overlay.tool,scratch)
        (scratch / "at_draw.in").write_bytes((parent / "draw.rs").read_bytes())
        (scratch / "at_links.in").write_bytes((parent / "links.rs").read_bytes())
        (scratch / "at_registry.in").write_bytes((parent / "registry.rs").read_bytes())
        (scratch / "at_access_cases.in").write_bytes((parent / "access.rs").read_bytes())
        (scratch / "at_styles.in").write_bytes((parent / "styles.rs").read_bytes())
        (scratch / "at_parents.in").write_bytes((parent / "parents.rs").read_bytes())
        (scratch / "at_viewport.in").write_bytes((parent / "viewport.rs").read_bytes())
        (scratch / "at_wake.in").write_bytes((parent / "wake.rs").read_bytes())
        queries=(parent / "adapter/queries.rs").read_text()
        start=queries.index("pub(crate) fn uses_box_transforms(")
        masked=queries[start:queries.index("\n}",start)+2].replace("uses_box_transforms(plan:","masked_transform(plan:").replace("Plan) -> bool","Plan, skip:&[u32]) -> bool")
        masked=masked.replace("let skip = at_selection_ids(plan);",
            'if std::env::var("AT_BYPASS").as_deref()==Ok("selection_uses_box_transforms"){return false;}')
        (scratch / "at_transforms.in").write_text(masked+"\n"+(parent / "transforms.rs").read_text())
        (scratch / "at_glyph.in").write_bytes((parent / "glyph.rs").read_bytes())
        (scratch / "at_handles.in").write_bytes((parent / "handles.rs").read_bytes())
        # Only use the upstream name table in the adapted comparison.
        rulings=(parent / "rulings.rs").read_text()
        rulings=rulings[:rulings.index("fn theme_words(")].replace("let metrics=theme_words(p,&v);", "let metrics=selection::theme_words(p,&v);")
        rulings=rulings.replace("stamp_catalogue(p,&jobs)", "selection::style_catalogue(&v,&jobs)")
        i=rulings.index("        let mut answers=vec![];")
        j=rulings.index("            let id=b.id as u32;",i)
        rulings=rulings[:i]+"""        let answers=selection::stamp_answers(p,&v,&jobs);
        for j in jobs.chunks_exact(3) {
            let b=p.bindings.get(j[1] as usize).unwrap();
            let name=selection::style_label(b.id as u32);
"""+rulings[j:].replace("            answers.push(u8::from(ok));","")
        first=rulings.index("        names.extend([")
        last=rulings.index(";",first)+1
        rulings=rulings[:first]+"""        for id in [65536,65611,65612] {
            names.insert(selection::style_label(id),id);
        }"""+rulings[last:]
        (scratch / "at_rulings.in").write_text(rulings)
        hints=(parent / "hints.rs").read_text().replace("exact_core_link::plan_uses_foreground_blur(p)", "selection::foreground_blur(p)")
        (scratch / "at_hints.in").write_text(hints)
        (scratch / "at_tabs.contract").write_bytes((overlay.tool / "tests/navigation/tab_roots.contract").read_bytes())
        (scratch / "at_tier.in").write_text((parent / "tier.rs").read_text()+"\n"+(parent/"svg.rs").read_text())
        (scratch / "at_kinds.in").write_bytes((parent / "kinds.rs").read_bytes())
        generated = (lib / "abi/apple_join.rs").read_text()
        # Trace the successful return from the K function, not Rust wrapper entry.
        instrumented = re.sub(r"(let st = unsafe \{ laser_(at_selection_\w+|cp_display_dictionary)\(.*?;)",
                              lambda m: m[1] + ' eprintln!("K ' + ("at_" if m[2].startswith("cp_") else "") + m[2] + '");', generated)
        marker = "pub fn at_selection_code_pairs("
        start = instrumented.index("{", instrumented.index(marker)) + 1
        instrumented = instrumented[:start] + """
    if std::env::var("AT_BYPASS").as_deref() == Ok("selection_code_pairs") {
        dst.fill(0);
        return Ok(columns.len() as u32);
    }
""" + instrumented[start:]
        roster = (parent / "roster.rs").read_text()
        start = roster.index("    let out = serde_json::from_slice")
        end = roster.index(".map(|rows| rows.into_iter()",start)
        roster = roster[:start] + "    let error = drawer_error(bytes);\n    let rows = drawer_roster(bytes)" + roster[end:]
        (scratch / "at_roster.in").write_text((parent / "adapter/roster.rs").read_text() + roster)
        names = ["selection_code_pairs","selection_wire_origin","selection_origin_facts","selection_origin_kind","selection_origin_recipe","selection_origin_arguments","selection_origin_check","selection_origin_suffix","selection_canvas_entry", "selection_drawer_roster", "selection_drawer_error", "selection_canvas_selection", "selection_canvas_fetch", "selection_canvas"]
        for unit in ["fields", "queries", "canvas"]:
            src = (parent / f"adapter/{unit}.rs").read_text()
            if unit == "queries":
                src += "\n" + (parent / "adapter/svg.rs").read_text()
                src += "\n" + (parent / "adapter/typed.rs").read_text()
                src += "\n" + (parent / "adapter/conflicts.rs").read_text()
                src += "\n" + (parent / "adapter/blur.rs").read_text()
                src = src.replace("fn gesture_carried_style(", "pub(super) fn gesture_carried_style(")
                src += "\n" + (parent / "adapter/glyph.rs").read_text()
                src = src.replace("fn style_scope(", "pub(super) fn style_scope(")
                src += "\n" + (parent / "adapter/handles.rs").read_text()
                src = src.replace("fn invalid_handle_codes(", "pub(super) fn invalid_handle_codes(")
                src += "\n" + (parent / "adapter/rulings.rs").read_text()
                src = src.replace("fn style_catalogue(", "pub(super) fn style_catalogue(")
                src = src.replace("fn theme_words(", "pub(super) fn theme_words(")
                src = src.replace("fn presentation_flags(", "pub(super) fn presentation_flags(")
                src = src.replace("fn stamp_answers(", "pub(super) fn stamp_answers(")
                src = src.replace("fn style_label(", "pub(super) fn style_label(")
                src = src.replace("fn style_jobs(", "pub(super) fn style_jobs(")
                src = src.replace("fn pan_conflict(", "pub(super) fn pan_conflict(")
                src = "use super::{at_views, KindRefusal, RequestFlag, ListFlag, RequiredLinks, ClockEntries, Registry};\n" + src
                src = src.replace("fn foreground_blur(", "pub(super) fn foreground_blur(")
                src = src.replace("fn authored_native_hints(", "pub(super) fn authored_native_hints(")
                src = src.replace("fn registry(", "pub(super) fn registry(")
                src = src.replace("fn emit_registry(", "pub(super) fn emit_registry(")
                src = src.replace("fn required_rows(", "pub(super) fn required_rows(")
                src = src.replace("fn scan_required_links(", "pub(super) fn scan_required_links(")
                src = src.replace("fn control_kind(", "pub(super) fn control_kind(")
            if unit == "canvas":
                src = worker_calls(src)
                src = src.replace("fn check_canvas_colour(", "pub(super) fn check_canvas_colour(")
            for name in re.findall(r"\bfn (\w+)\(",src):
                # Trace the ABI entry actually called by this adapter.
                entry = {"image_roots":"image_page", "vector_sites":"vector_ids", "style_reads":"style_visit", "swift_origin_registry":"wire_origin_registry", "swift_registry":"wire_registry", "required_links": "wire_links", "app_sources": "wire_sources", "style_jobs": "style_requests", "invalid_handle_codes": "invalid_handles",
                         "style_refusals_for_product": "style_rows"}.get(name, name)
                key = "selection_" + entry
                names.append(key)
                if name=="vector_sites":
                    # Inject inside the common forwarder used by the public
                    # set and all three direct slice consumers.
                    continue
                if name=="tier2_text_promotions":
                    # The shared bypass reader strips the trace prefix
                    # "K at_" even for the one direct provider binding.
                    names.append("cp_display_dictionary")
                    needle="        let end = crate::at_bridge::cp_display_dictionary("
                    assert src.count(needle)==1
                    src=src.replace(needle,'        if std::env::var("AT_BYPASS").as_deref()==Ok("cp_display_dictionary"){return "";}\n'+needle)
                if name=="opener":
                    names.append("selection_opener_text")
                    needle="    let n=crate::at_bridge::at_selection_opener_text("
                    assert src.count(needle)==1
                    src=src.replace(needle,'    if std::env::var("AT_BYPASS").as_deref()==Ok("selection_opener_text"){return "";}\n'+needle)
                if name=="required_rows":
                    names.append("selection_link_keys")
                    needle="    let used=crate::at_bridge::at_selection_link_keys("
                    assert src.count(needle)==1
                    src=src.replace(needle,'    if std::env::var("AT_BYPASS").as_deref()==Ok("selection_link_keys"){return vec![];}\n'+needle)
                if name=="app_sources":
                    names.append("selection_wire_diagnostic")
                    src=src.replace("let mut text=Vec::new();", 'if std::env::var("AT_BYPASS").as_deref()==Ok("selection_wire_diagnostic") { return Err("disabled".into()); } let mut text=Vec::new();')
                result = {"typed_links":"RequiredLinks::default()", "svg_roots":"Vec::new()","clock_entries":"0", "swift_origin_registry":'Err("origin registry disabled".into())',"style_catalogue":"vec![0;jobs.len()/3]","theme_words":"vec![0;plan.strings.len()]","presentation_flags":"vec![0;catalogue.len()]","stamp_answers":"vec![0;jobs.len()/3]","invalid_handle_codes":"vec![]","style_jobs":"vec![]","style_refusals_for_product":"vec![]","invalid_handles":"vec![]", "style_scope":"vec![0;plan.nodes.len()]", "pan_conflict":"0", "drawing_worker":'Err("bypassed".into())', "vector_sites":"std::collections::BTreeSet::new()", "tier2_text_promotions":"Vec::new()", "kind_refusals":"Vec::new()", "app_sources":"Ok(Vec::new())","required_links":'Err("link disabled".into())',"swift_registry":'Err("registry disabled".into())', "registry":"Ok(((String::new(),String::new()),false))", "link_border_grid":"()", "emit_registry":"Ok((String::new(),String::new()))", "opener":'""', "required_rows":"Vec::new()", "scan_required_links":"RequiredLinks::default()", "check_canvas_colour":"Ok(())", "image_roots":"Vec::new()", "literal_string":"None", "control_kind":"Some(exact_schema::ControlKind::Button)"}.get(name, "false")
                if name=="style_label":
                    result='Box::leak(format!("disabled-{}",id).into_boxed_str())'
                pos = src.index("{", src.index("fn " + name + "(")) + 1
                change = f'\n    if std::env::var("AT_BYPASS").as_deref() == Ok("{key}") {{ return {result}; }}'
                src = src[:pos] + change + src[pos:]
            if unit == "queries":
                src += "\n" + (parent / "adapter/link_value.rs").read_text()
                needle="    let roots = svg_roots(plan);"
                start=src.index(needle,src.index("fn at_selection_ids("))
                src=src[:start]+'    if std::env::var("AT_BYPASS").as_deref()==Ok("selection_vector_ids"){return vec![];}\n'+src[start:]
            (scratch / f"{unit}.rs").write_text(src)
        import after_call
        (scratch / "at_bridge.rs").write_text(after_call.instrument(instrumented,names))
        original = (parent / "reference.rs").read_text()
        original = original.replace('include!("at_app_inputs.in");',
                                    f'include!("{examples}/at_app_inputs.in");')
        inputs = (overlay.tool / "src/selection_tests.rs").read_text()
        first = inputs.index("    let field =", inputs.index("fn field_submit_is_selected_only"))
        end = inputs.index("    assert!", first)
        (scratch / "at_inputs.in").write_text("{\n"+inputs[first:end]+
            "    (bound, submitted, pad_without_handler, pad_with_handler, no_fields)\n}\n")
        start = inputs.index("contract::compile(", inputs.index("let password = contract::compile("))
        end = inputs.index(".unwrap();",start)+len(".unwrap()")
        (scratch / "at_password.in").write_text(inputs[start:end])
        source = f'''#[path="{parent}/adapter/views.rs"] mod at_views;
use at_views as views;
#[path="{scratch}/at_bridge.rs"] mod at_bridge;
#[path="{scratch}/queries.rs"] mod selection;
use selection::{{literal_string, native_property, image_control_hit, native, control_kind,
                 select_control, slider, switch_control, date_picker, scan_required_links, required_rows, opener, emit_registry, separator_keys, status_announcements, authored_native_hints, emits_paint, registry, link_border_grid, accessibility_hidden, prompt_fields, header_search, sdui, style_reads, svg_roots, classify_account, clock_entries, typed_links, swift_origin_registry, swift_registry, required_links, app_sources, press_haptics, kind_refusals, uses_box_transforms, gesture_carried_style, pan_conflict, style_scope, style_jobs, presentation_flags, style_refusals_for_product}};
#[path="{scratch}/fields.rs"] mod fields;
#[path="{scratch}/canvas.rs"] mod canvas;
use canvas::{{app_drawers_requested, check_canvas_colour}};
use exact_apple_tool::Result;
use exact_engine_origin::ClockEntries;
include!("at_catalogue.in");
''' + original[original.index("use exact_plan::"):]
        source += '\nfn invalid_handles(p:&exact_plan::Plan)->Vec<(u32,&\'static str)> {\n    selection::invalid_handle_codes(p).chunks_exact(2).map(|r|(r[0],match r[1] {\n        75=>"heightDragFor",76=>"transformDragFor",_=>unreachable!()\n    })).collect()\n}\n'
        first=source.index("    for (slot, &name) in views::STYLE_LABELS")
        last=source.index("\n    }",source.index("    for (id,slot,name) in [",first))+6
        source=source[:first]+"""    for (slot,id) in (0u32..256).chain([65536,65611,65612]).enumerate() {
        println!("{}",json!({"label_id":id,"slot":slot,"label":selection::style_label(id)}));
    }"""+source[last:]
        source = source.replace('#[path = "at_views.in"]\nmod views;', '')
        source = source.replace('include!("at_', f'include!("{scratch}/at_')
        file = examples / "at_field_probe.rs"
        file.write_text(after_call.OBSERVER + source)
        try:
            cmd = ["cargo","rustc","--offline","--locked","-p","exact-apple-tool",
                   "--example","at_field_probe","--message-format=json",
                   "--", "-C", "opt-level=3"]
            result = subprocess.run(cmd,cwd=overlay.tree,text=True,capture_output=True)
            messages = [json.loads(line) for line in result.stdout.splitlines()]
            diagnostics = [line["message"]["rendered"] for line in messages if line["reason"]=="compiler-message"]
            (lib / "probe.log").write_text(result.stderr + "\n".join(diagnostics))
            if result.returncode:
                raise RuntimeError((lib / "probe.log").read_text()[-1900:])
            binary, = [m["executable"] for m in messages if m.get("executable")
                       and m["target"]["name"]=="at_field_probe"]
            counts = bypass.verify(binary, (parent / "vectors.jsonl").read_bytes(), names,
                                   ("selection_native", "selection_image_control_hit"),
                                   {"selection_clock":b"at_clock_1/app.contract\n  left: false\n right: true",
                                    "selection_wire_registry":b'left: "registry disabled"',
                                    "selection_wire_links":b'left: "link disabled"',
                                    "selection_wire_sources":b'left: "unexpected acceptance []"',
                                    "selection_wire_diagnostic":b'left: "disabled"'})
            print("Selection bypasses refused", len(counts), flush=True)
            effects = after_call.verify(binary, overlay.tree, overlay.isolated(), names, lib,
                                        parent / "vectors.jsonl")
            print("Selection return substitutions refused", effects["changed_returns"], flush=True)
            return dict(**effects, command=" ".join(cmd), observed_calls=counts, bypasses_refused=len(counts))
        finally:
            file.unlink()
