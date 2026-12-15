"""Run a Cargo example against the unchanged Exact3 package in scratch."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
from fixtures import scene_inputs, draw_inputs, worker_inputs, conflict_inputs

def harvest(work, root):
    tree = work / "exact3"
    subprocess.run([sys.executable, "-B", "oracle/workspace.py"], cwd=root, check=True)
    import scene_tables
    scene_tables.validate(tree)
    import wire_labels
    wire_labels.validate(tree)
    app = tree / "apple/tool"
    source = (app / "src/selection_tests.rs").read_text()
    start = source.index("    let field =", source.index("fn field_submit_is_selected_only"))
    end = source.index("    assert!", start)
    examples = app / "examples"
    (examples / "at_inputs.in").write_text("{\n" + source[start:end] +
        "    (bound, submitted, pad_without_handler, pad_with_handler, no_fields)\n}\n")
    password = source.index("let password = contract::compile(", source.index("fn ordinary_bound_editors"))
    begin = source.index("contract::compile(", password)
    end = source.index(".unwrap();", begin) + len(".unwrap()")
    (examples / "at_password.in").write_text(source[begin:end])
    selection = (app / "src/selection.rs").read_text()
    excerpts = ["use exact_apple_stamp::classify::container_nodes;"]
    excerpts.append("use exact_apple_tool::selection::vector_sites;")
    excerpts.append("fn typed_links(p:&Plan,o:Option<&exact_plan::collection::CollectionPlan>)->RequiredLinks{o.map_or_else(||required_plan_links(p),required_collection_links)}")
    excerpts.append("fn classify_account(p:&Plan)->bool{p.needs_account_classification()}")
    excerpts.append("fn clock_entries(o:&exact_plan::collection::CollectionPlan)->u32{ClockEntries::for_plan(o).bits() as u32}")
    shutil.copyfile("oracle/roster.rs", examples / "at_roster.in")
    start=selection.index("pub(crate) fn uses_box_transforms(")
    end=selection.index("\n}",start)+2
    masked=selection[start:end].replace("uses_box_transforms(plan:", "masked_transform(plan:").replace("Plan) -> bool", "Plan, skip:&[u32]) -> bool")
    masked=masked.replace("let vectors = vector_sites(plan);","let vectors = skip;")
    (examples/"at_transforms.in").write_text(masked+"\n"+Path("oracle/transforms.rs").read_text())
    excerpts.append("fn svg_roots(plan:&Plan)->Vec<u32>{exact_vector::lower::lower_plan(plan,None).0.into_iter().map(|r|r.site).collect()}")
    (examples/"at_tier.in").write_text(Path("oracle/tier.rs").read_text()+"\n"+Path("oracle/svg.rs").read_text())
    shutil.copyfile("oracle/kinds.rs", examples / "at_kinds.in")
    shutil.copyfile("oracle/wake.rs", examples / "at_wake.in")
    shutil.copyfile("oracle/viewport.rs", examples / "at_viewport.in")
    shutil.copyfile("oracle/parents.rs", examples / "at_parents.in")
    for name in ["fn required_rows(", "pub(crate) fn opener(", "fn scan_required_links(", "pub(crate) fn native_property(", "fn ancestor_nodes(", "pub(crate) fn accessibility_hidden(",
                 "pub(crate) fn prompt_fields(", "pub(crate) fn header_search(",
                 "pub(crate) fn sdui(", "pub(crate) fn style_reads(", "pub(crate) fn swift_registry(", "pub(crate) fn required_links(", "pub(crate) fn required_plan_links(", "pub(crate) fn app_sources(", "pub(crate) fn press_haptics(",
                 "fn has_reorder_handle(", "fn gesture_carried_style(", "pub(crate) fn uses_box_transforms(", "fn scene_table(", "fn native_kind(", "pub(crate) fn kind_refusals(",
                 "pub(crate) fn image_control_hit(", "fn control_kind(",
                 "pub(crate) fn select_control(", "pub(crate) fn slider(",
                 "pub(crate) fn switch_control(", "pub(crate) fn date_picker("]:
        start = selection.index(name)
        end = selection.index("\n}", start) + 2
        excerpts.append(selection[start:end])
    a=selection.index("    fn for_plan(",selection.index("impl OriginCollection {"))
    b=selection.index("\n    }",a)+6
    excerpts.append("use exact_plan::collection::{Admission,CollectionPlan};\nuse exact_engine_origin::notebook_write_stamps;\nimpl OriginCollection {\n"+selection[a:b]+"\n}")
    for name in ["pub(crate) fn swift_origin_registry(", "pub(crate) fn origin_open(", "pub(crate) fn required_collection_links(", "fn registry(", "pub(crate) fn link_border_grid(", "fn emit_registry("]:
        start = selection.index(name)
        end = selection.index("\n}", start) + 2
        excerpts.append(selection[start:end])
    shutil.copyfile("oracle/registry.rs", examples / "at_registry.in")
    for name in ["fn accessibility_rows(", "fn names_role(", "pub(crate) fn separator_keys(",
                 "pub(crate) fn status_announcements("]:
        start = selection.index(name)
        end = selection.index("\n}", start) + 2
        excerpts.append(selection[start:end])
    shutil.copyfile("oracle/access.rs", examples / "at_access_cases.in")
    for name in ["fn authored_native_hints(", "pub(crate) fn emits_paint(", "fn selects_style("]:
        start = selection.index(name)
        end = selection.index("\n}", start) + 2
        excerpts.append(selection[start:end])
    shutil.copyfile("oracle/styles.rs", examples / "at_styles.in")
    a=selection.index("            let gesture =",selection.index("pub(crate) fn style_refusals_for_product("))
    b=selection.index("            let is_input =",a)
    decisions=selection[a:b].replace("            let (parents, promoted) = (&parents, &promoted);","")
    excerpts.append("""fn pan_conflict(plan:&Plan,_v:&views::Views,_fields:&[u32],i:usize,canvas:bool,
        _code:&mut [u32],_stack:&mut [u8])->u32 {
        let n=plan.nodes.get(i).unwrap();
""" + decisions + """
        u32::from(gesture)+2*u32::from(reorder_handle)+4*u32::from(competing_pan)
}""")
    shutil.copyfile("oracle/glyph.rs", examples / "at_glyph.in")
    a=selection.index("    let vectors =",selection.index("pub(crate) fn style_refusals_for_product("))
    b=selection.index("    plan.nodes\n",a)
    c=selection.index("                    let conflicts =",b)
    d=selection.index("                    let (name, carried) =",c)
    excerpts.append("""fn style_scope(plan:&Plan,tier2:bool)->Vec<u8> {
    use exact_schema::StyleId;
    use selection::requires_label_breaks;
""" + selection[a:b] + """
    plan.nodes.iter().enumerate().map(|(i,n)|{
        let id=StyleId::Hyphens as u32;
""" + selection[c:d] + """
        u8::from(vectors.contains(&(i as u32))) | (2*u8::from(conflicts))
    }).collect()
}""")
    shutil.copyfile("oracle/handles.rs", examples / "at_handles.in")
    excerpts.append("""fn invalid_handles(plan:&Plan)->Vec<(u32,&'static str)> {
        exact_core_plan::presentation::invalid_handles(plan).collect()
}""")
    (examples/"at_rulings.in").write_text(Path("oracle/rulings.rs").read_text()+"""fn presentation_flags(plan:&Plan,jobs:&[u32],catalogue:&[u8])->Vec<u8> {
    use exact_core_plan::presentation;
    jobs.chunks_exact(3).zip(catalogue).map(|(j,&bits)|{
        let b=plan.bindings.get(j[1] as usize).unwrap();
        bits | u8::from(presentation::carries(plan,&b))<<3 |
            u8::from(presentation::planar_rotation(plan,&b).is_some())<<4
    }).collect()
}
""")
    a=selection.index("pub(crate) fn style_refusals_for_product(")
    b=selection.index("\n}",a)+2
    excerpts.append("use selection::{requires_label_breaks,tier2_carried_style};\n"+selection[a:b])
    excerpts.append("""fn style_jobs(plan:&Plan,_v:&views::Views,scope:&[u8],pan:&[u8])->Vec<u32>{
        use exact_schema::StyleId;
        let mut jobs=Vec::new();
        for (i,n) in plan.nodes.iter().enumerate(){
            if scope[i]&1!=0 {continue;}
            for j in n.bindings.iter() {
                let b=plan.binding(j);
                if b.kind!=BindingKind::Style {continue;}
                let id=b.id as u32;
                let conflicts=(id==StyleId::Hyphens as u32 || id==StyleId::TextBoxTrim as u32)
                    && scope[i]&2!=0;
                jobs.extend([i as u32,j.0,(pan[i] as u32&1)|2*u32::from(conflicts)]);
            }
        }
        jobs
    }""")
    shutil.copyfile("oracle/hints.rs", examples / "at_hints.in")
    shutil.copyfile(app/"tests/navigation/tab_roots.contract",examples/"at_tabs.contract")
    canvas = (app / "src/selection/canvas.rs").read_text()
    for name in ["pub(crate) fn app_drawers_requested(", "fn check_canvas_colour("]:
        start = canvas.index(name)
        end = canvas.index("\n}", start) + 2
        excerpts.append(canvas[start:end])
    (examples / "at_property.in").write_text("\n".join(excerpts) + "\n")
    import origin_inputs
    origin_inputs.generate(app,examples)
    scene_inputs(app, examples)
    draw_inputs(app, examples)
    worker_inputs(app, examples)
    conflict_inputs(app,examples)
    shutil.copyfile("oracle/draw.rs", examples / "at_draw.in")
    (examples/"at_views.in").write_text(Path("oracle/adapter/views.rs").read_text()+"\n"+
                                        Path("oracle/style_labels.rs").read_text())
    shutil.copyfile("oracle/links.rs", examples / "at_links.in")
    (examples / "at_link_words.in").write_text(Path("oracle/links.rs").read_text().split("fn link_record(")[0])
    shutil.copyfile("oracle/generated_roster.rs", examples / "at_generated_roster.in")
    shutil.copyfile("oracle/generated_access.rs", examples / "at_generated_access.in")
    shutil.copyfile("oracle/generated_svg.rs", examples / "at_generated_svg.in")
    shutil.copyfile("oracle/generated_links.rs", examples / "at_generated_links.in")
    shutil.copyfile("oracle/reference.rs", examples / "at_selection.rs")
    cmd = ["cargo", "run", "--offline", "--locked", "-p", "exact-apple-tool", "--example", "at_selection"]
    log = work / "selection/harvest.log"
    actual = work / "selection/actual.jsonl"
    with log.open("wb") as errors, actual.open("wb") as data:
        result = subprocess.run(cmd, cwd=tree, stdout=data, stderr=errors)
    if result.returncode:
        raise RuntimeError(log.read_text()[-1800:])
    return " ".join(cmd), actual

if __name__ == "__main__":
    print(harvest(Path(os.environ["AT_WORK"]), Path.cwd().parent))
