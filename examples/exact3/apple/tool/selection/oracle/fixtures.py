"""Borrow private Rust decisions and the original image and native fixtures."""

from pathlib import Path

def scene_inputs(app, examples):
    tests = (app / "src/image_hit_selection_tests.rs").read_text()
    start = tests.index("    for (name, body, expected)")
    end = tests.rindex("\n}")
    image = tests[start:end].replace('        assert!(native(',
        '        record(&format!("scene-{name}"), &plan);\n        assert!(native(')
    tests = (app / "src/selection_tests.rs").read_text()
    native_cases = []
    for name in ["native_sources_follow_the_control", "scroll_maintenance_follows"]:
        start = tests.index("    for (body", tests.index("fn " + name))
        end = tests.index("\n}", start)
        native_cases.append(tests[start:end].replace("        assert_eq!(",
            '        record(&format!("scene-' + name + '-{body}"), &plan);\n        assert_eq!('))
    (examples / "at_scene.in").write_text("{\n" + "\n".join([image, *native_cases]) + "\n}\n")
    start = tests.index("    let symbols =", tests.index("fn a_non_image_product_refuses"))
    end = tests.index("    assert_eq!", start)
    (examples / "at_symbols.in").write_text("{\n" + tests[start:end] + "    symbols\n}\n")
    start = tests.index("    let source =", tests.index("fn canvas_colour_admission_names"))
    end = tests.index("    let fixture_root", start)
    (examples / "at_canvas.in").write_text("{\n" + tests[start:end] +
        '    [source("\\"display-p3\\""), source("shade"), source("\\"srgb\\"")]\n}\n')
    tier = (app / "src/tier2_selection_tests.rs").read_text()
    start = tier.index("    let plan = contract::compile(", tier.index("fn only_a_plan_with_a_switch_links"))
    end = tier.index("    assert!", start)
    (examples / "at_switch.in").write_text("{\n" + tier[start:end] + "    plan\n}\n")
    selection = (app / "src/selection.rs").read_text()
    start = selection.index("#[derive(")
    end = selection.index("pub(crate) fn app_sources(")
    (examples / "at_link_types.in").write_text(selection[start:end])
    catalogue = (app.parent / "link_table.rs").read_text()
    # The registry inputs enumerate the original catalogue in both
    # arms. Keep the macro local to the fixture, outside the adapter.
    import os
    original = (Path(os.environ["RUST_TREE"]) / "apple/tool/src/selection.rs").read_text()
    a = original.index("macro_rules! presenter")
    b = original.index("mod canvas;",a)
    (examples / "at_catalogue.in").write_text(catalogue + "\n" + original[a:b])
    start = tests.index("fn list_plan(")
    end = tests.index("fn list_calls(", start)
    seek = tests.index("const ROW_SEEK:")
    seek_end = tests.index("\n",seek)
    a = tests.index("    let reply_plan = contract::compile(")
    b = tests.index("    let window = list_plan(", a)
    inputs = tests[start:end] + tests[seek:seek_end] + "\n" + tests[a:b]
    (examples / "at_link_plans.in").write_text("{\n"+inputs+
        '    [reply_plan, list_plan(""), list_plan(ROW_SEEK)]\n}\n')
    a = selection.index("#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub(crate) enum OriginCollection")
    b = selection.index("\n}", a)+2
    start = selection.index("    pub(crate) fn constructor(",b)
    end = selection.index("\n    }",start)+6
    first = selection.index("#[derive(Clone, Copy)]\nenum Registry")
    last = selection.index("\n}",first)+2
    kinds = selection[a:b]+"\nimpl OriginCollection {\n"+selection[start:end]+"\n}\n"+selection[first:last]
    if "at_origin_recipe(self)" in kinds:
        # The linked constructor needs the same helper in this separate
        # registry fixture as it does in the collection fixture.
        start=selection.index("fn at_origin_recipe(")
        end=selection.index("\n}",start)+2
        kinds+="\n"+selection[start:end]
    (examples / "at_registry_types.in").write_text(kinds+"\n")
    import re
    # Use the exact manifests and application sources from all three
    # ignored clock tests. Never start the listener or a simulator here.
    import json
    clocks = (app / "tests/clock_selection.rs").read_text()
    manifests = re.findall(r'        r#"(.*?)"#,', clocks, re.S)
    if len(manifests)!=6 or 'root.join("apps/apple-vectors/app.contract")' not in clocks:
        raise ValueError("clock selection fixtures changed")
    paths = [app.parents[1] / "apps/apple-vectors/app.contract"]
    for i in range(0,6,2):
        parent = examples / f"at_clock_{i//2}"
        parent.mkdir(exist_ok=True)
        (parent / "app.json").write_text(manifests[i])
        paths.append(parent / "app.contract")
        paths[-1].write_text(manifests[i+1])
    (examples / "at_clocks.in").write_text(json.dumps([str(p) for p in paths],ensure_ascii=False)+"\n")
    registry = (app / "src/registry_selection_tests.rs").read_text()
    samples = []
    for group, access in re.findall(r"emit\(\s*&\[([^\]]*)\],\s*(true|false|accessible),?\s*\)", registry):
        flags = ["false","true"] if access=="accessible" else [access]
        for flag in flags:
            samples.append(f'    registry_record(&[{group}], {flag}, 0, 0, false, false);')
    if len(samples)!=6:
        raise ValueError(f"expected all six calls from the two registry tests, got {samples}")
    # Even on macOS, harvest the two inputs of the Linux-only linker
    # probe verbatim. Its symbol and execution assertions still need Linux.
    start=tests.index("fn list_seek_registry_archive_keeps_seek_code_outside_the_window_row(")
    end=tests.index("\n}",start)
    loop=next(line for line in tests[start:end].splitlines() if "for (selected, rows) in" in line)
    assert "let (header, _) = emit(rows, false).unwrap();" in tests[start:end]
    samples.extend([loop.replace("(selected, rows)","(_, rows)"),
                    "        registry_record(rows, false, 0, 0, false, false);","    }"])
    # The ignored Canvas link test can fail in the release build before
    # reaching emit(). Exercise every fixture and row independently.
    start=tests.index("fn canvas_product_needs_registry_rows_for_list_window_and_seek(")
    end=tests.index("\n}",start)
    body=tests[start:end]
    begin=body.index("        for (name, rows) in [")
    stop=body.index("            let (header, _) = emit(rows, false).unwrap();",begin)
    samples.extend([body[begin:stop].replace("(name, rows)","(_, rows)"),
                    "            registry_record(rows, false, 0, 0, false, false);","        }"])
    assert 'app.join("app.contract")' in body and 'fixture.join("retired-wake.contract")' in body
    assert 'contract::compile_path(&root.join("apps/hello/app.contract"))' in tests
    assert 'let rows = required_rows(&required_links(bytes).unwrap());' in tests
    (examples / "at_registry_cases.in").write_text("{\n"+"\n".join(samples)+"\n}\n")
    account=(app/"src/selection_account_tests.rs").read_text()
    credential=next(row for row in account.splitlines() if row.startswith("const CREDENTIALED:"))
    (examples / "at_credential.in").write_text("{\n"+credential+"\ncontract::compile(CREDENTIALED).unwrap()\n}\n")
    start=selection.index("    let plan = |body|",selection.index("fn separator_keys_follow_"))
    end=selection.index("    let passive =",start)
    cases=selection[selection.index("    let passive =",end):selection.index("\n}",end)]
    bodies=re.findall(r'plan\(\s*(r#"[^#]*"#|"(?:[^"\\]|\\.)*")',cases)
    assert len(bodies)==5,bodies
    access=tests.index("fn an_accessibility_role_or_state_selects")
    f=tests.index("    let view = |body:",access)
    g=tests.index("    // Seeds:",f)
    h=tests.index("\n}",g)
    views=re.findall(r'"      (?:[^"\\]|\\.)*"',tests[g:h])
    assert len(views)==5,views
    (examples/"at_access.in").write_text("{\n"+selection[start:end]+tests[f:g]+
        "\n    ["+",\n     ".join(["plan("+b+")" for b in bodies]+["view("+b+")" for b in views])+"]\n}\n")
    grid=(app/"src/selection_border_tests.rs").read_text()
    a=grid.index("    for (row, selected)")
    b=grid.index("        let (header, swift)",a)
    body=grid[a:b].replace("row, selected","row, _selected")
    (examples/"at_borders.in").write_text("{\n"+body+"        grid_case(&plan);\n    }\n}\n")
    # Harvest both sides of the removed-region-edge seed, and preserve
    # the original contract literals for prompt and router selection.
    a=tests.index("    for (body, selected)",tests.index("fn accessibility_hidden_follows_the_hidden"))
    b=tests.index("        assert_eq!(accessibility_hidden",a)
    parent_inputs=tests[a:b].replace("body, selected","body, _selected")+'        parent_record(&plan);\n    }\n'
    a=tests.index("    for (form, region)",tests.index("fn accessibility_hidden_follows_each"))
    b=tests.index("        assert!(",a)
    parent_inputs+=tests[a:b]+'        parent_record(&plan);\n        plan.regions[0].parent=None;\n        parent_record(&plan);\n    }\n'
    a=tests.index("    let check =",tests.index("fn check_prompt_fields"))
    b=tests.index("\n}",a)
    prompt=tests[a:b]
    prompt=prompt[:prompt.index("        assert!")]+"        parent_record(&plan);\n"+prompt[prompt.index("    };"):]
    prompt=prompt.replace("|source, selected|","|source, _selected|")
    for name in ["self-hidden-prompt","field-beside-alert"]:
        fixture=(app/f"tests/accessibility/{name}.contract").read_bytes()
        (examples/f"at_{name}.contract").write_bytes(fixture)
        prompt=prompt.replace(f"../tests/accessibility/{name}.contract",f"at_{name}.contract")
    hooks=(app/"src/build/swift_hooks_tests.rs").read_text()
    a=hooks.index("    let body =",hooks.index("fn header_search_selects_the_uikit_editor"))
    b=hooks.index("    assert!",a)
    c=hooks.index("    for (routes",b)
    d=hooks.index("        let mut sources",c)
    router=hooks[a:b]+'    parent_record(&body);\n'+hooks[c:d].replace("kind, selected","kind, _selected")+'        parent_record(&plan);\n    }\n'
    a=hooks.index("    for (style, selected)",hooks.index("fn only_header_candidates_link_pinning"))
    b=hooks.index("        let hooks =",a)
    pin=hooks[a:b]+'        assert_eq!(exact_apple_tool::selection::pinned_headers(&plan),selected);\n        parent_record(&plan);\n    }\n'
    (examples/"at_parent_inputs.in").write_text("{\n"+parent_inputs+prompt+"\n"+router+pin+"}\n")
    # Take the viewport inputs directly from the Swift-hook test, without
    # rebuilding the hook state in the pure selection comparison.
    start=hooks.index("fn fold_env_selection_omits_hello")
    end=hooks.index("\n}",start)
    section=hooks[start:end]
    rows=[]
    for name in ["hello","notes","keyboard","segments","regions_only","segment_style_only","split_plan","plain_viewport_pointer"]:
        a=section.index("    let "+name+" =")
        b=section.index(".unwrap();",a)+len(".unwrap();")
        rows.append(section[a:b].replace("crate::root()","exact_apple_tool::root()").replace(
            "../../../../contract/corpus/segments.contract","at_segments.contract"))
        rows.append(f"    viewport_record(&{name});")
    (examples/"at_segments.contract").write_bytes((app.parents[1]/"contract/corpus/segments.contract").read_bytes())
    a=section.index("    for (name, ty)")
    b=section.index("        assert!",a)
    rows.append(section[a:b]+"        viewport_record(&plan);\n    }")
    rows.append("    plain_viewport_pointer")
    (examples/"at_viewport_inputs.in").write_text("{\n"+"\n".join(rows)+"\n}\n")
    suspension=(app/"src/suspension_selection_tests.rs").read_text()
    a=suspension.index("    let cases =")
    b=suspension.index("    let mut mismatches")
    cases=suspension[a:b].replace("../../../apps/hello/app.contract","at_hello.contract")
    (examples/"at_hello.contract").write_bytes((app.parents[1]/"apps/hello/app.contract").read_bytes())
    (examples/"at_suspension.in").write_text("{\n"+cases+"    cases\n}\n")
    a=selection.index("#[derive(Debug)]\npub(crate) struct KindRefusal")
    b=selection.index("\n}",a)+2
    (examples/"at_kind_type.in").write_text(selection[a:b]+"\n")
    a=tier.index("    let select_plan =",tier.index("fn select_is_admitted_and_unpresented"))
    b=tier.index("    use crate::selection::",a)
    c=tier.index("    let checkbox_plan =",b)
    d=tier.index("    assert!",c)
    f=tests.index("    let prose =",tests.index("fn native_metadata_and_appearance"))
    g=tests.index("    assert!",f)
    h=tests.index("    let fixture =",g)
    j=tests.index("    assert!",h)
    (examples/"at_admission.contract").write_bytes((app/"tests/scene_admission/app.contract").read_bytes())
    inputs=tier[a:b]+tier[c:d]+tests[f:g]+tests[h:j].replace("../tests/scene_admission/app.contract","at_admission.contract")
    (examples/"at_kind_inputs.in").write_text("{\n"+inputs+"    [select_plan,checkbox_plan,prose,fixture]\n}\n")
    # Extract the original auto, balance and justify plan expressions.
    tier_inputs=[]
    for name in ['auto_plan','balance_plan','justify']:
        start=tier.index(f"    let {name} =")
        end=tier.index(".unwrap();",start)+len(".unwrap();")
        tier_inputs.append(tier[start:end]+f"\n    tier_record(&{name},None);\n")
    (examples/"at_tier_inputs.in").write_text("{\n"+"".join(tier_inputs)+"}\n")
    stamp=(app.parent/"stamp/src/classify.rs").read_text()
    start=stamp.index("fn vector_descendants(")
    end=stamp.index("\n}",start)+2
    (examples/"at_descendants.in").write_text(stamp[start:end]+"\n")
    a=tier.index("    for (styles, selects, policies)",tier.index("fn ordinary_scale_selects"))
    b=tier.index("        assert!(style_refusals",a)
    scale=tier[a:b].replace("styles, selects, policies","styles, _selects, _policies")
    (examples/"at_transform_inputs.in").write_text("{\n"+scale+"        transform_record(&plan);\n    }\n}\n")

    # Keep the original contract expressions, including all grouped
    # row conflicts, unrelated promotions and written wrap variants.
    r= tier.index("fn written_break_word_uses")
    a= tier.index("    for (body, supported)",r)
    b= tier.index("        assert_eq!",a)
    inputs = tier[a:b].replace("body, supported","body, _supported")+"        ruling_record(&plan);\n    }\n"
    a=tier.index("    let source =",tier.index("fn grouped_row_uses_native"))
    b=tier.index("    assert_eq!",a)
    c=tier.index("    let mixed =",b)
    d=tier.index("    assert!",c)
    e=tier.index("    let switching =",d)
    f=tier.index("        assert!",e)
    inputs+=tier[a:b]+"    ruling_record(&plan);\n"+tier[c:d]+"    ruling_record(&mixed);\n"+tier[e:f]+"        ruling_record(&conflict);\n    }\n"
    a=tier.index("    let plan =",tier.index("fn textarea_fixed_overflow_wrap"))
    b=tier.index("    let refused =",a)
    inputs+=tier[a:b]+"    ruling_record(&plan);\n"
    inputs+=scale+"        ruling_record(&plan);\n    }\n"
    inputs+="".join(tier_inputs).replace("tier_record(&","ruling_record(&").replace(",None);",");")
    # These six original cases also supply the expanded provider
    # columns for the diagnostics group's earlier label projection.
    labels=(app/"src/lib_tests.rs").read_text()
    a=labels.index("    for style in [",labels.index("fn plain_label_styles_agree"))
    b=labels.index("            let per_app =",a)
    inputs+=labels[a:b]+'            let _=accepted;\n            ruling_record(&plan);\n        }\n    }\n'
    (examples/"at_ruling_inputs.in").write_text("{\n"+inputs+"}\n")

def draw_inputs(app, examples, probe=False):
    # Only the host roster closure and stderr sink are replaced. The
    # private selection body and its scene table come from pinned Rust.
    raw=(app/"src/selection/canvas.rs").read_text()
    start=raw.index("pub(crate) struct CanvasSelection")
    data=raw[start:raw.index("\n}",start)+2]+"\n"
    if probe:
        adapter=Path(__file__).parent/"adapter"
        source=(adapter/"draw.rs").read_text().replace("super::at_views::", "crate::at_views::")
        faults=[
            ("    let projection=crate::at_views::project(plan);","canvas_entry","if resident {2} else {0}"),
            ("    let v=crate::at_views::project(plan);","canvas_selection","Ok(out)"),
            ("    let mut state=[0;2];","canvas_fetch",'Err("bypassed".to_string())'),
            ("                let mut diagnostic=vec![0;value.len()+128];","drawer_error",'Err("bypassed".to_string())'),
            ("                names.resize(reply.len(),0);","drawer_roster",'Err("bypassed".to_string())'),
            ("    let mut bytes=Vec::new();","canvas","Ok(Vec::new())")]
        for mark,entry,answer in faults:
            assert source.count(mark)==1
            change=f'    if std::env::var("AT_BYPASS").as_deref()==Ok("selection_{entry}") {{ return {answer}; }}'
            source=source.replace(mark,change+"\n"+mark)
        data+=source+(adapter/"draw_probe.rs").read_text()
    else:
        i=raw.index("    let mut names =",raw.index("fn canvas_selection("))
        j=raw.index("    let roster =",i)
        k=raw.index("    let drawers = match roster",j)
        body=raw[i:j]+'''    *asked=true;
    let roster:Result<Vec<(String,usize)>>=reply.map(|v|v.into_iter().map(|(name,n)|(name.into(),n)).collect()).map_err(|e|e.into());
''' + raw[k:raw.index("\n}",k)+2]
        body=body.replace('eprintln!("UIKit plan node {site}, GPU surface ', 'warnings.push((site,format!("UIKit plan node {site}, GPU surface ').replace('{diagnostic}");','{diagnostic}")));')
        data+='''fn draw_answer(plan:&Plan,resident:bool,reply:std::result::Result<Vec<(&str,usize)>,&str>,
          asked:&mut bool,warnings:&mut Vec<(usize,String)>)->Result<CanvasSelection> {
''' + body
        a=raw.index("    if selected.refusals.is_empty()")
        b=raw.index("\n}",a)+2
        data+="\nfn at_draw_publish(selected:CanvasSelection)->Result<Vec<String>> {\n"+raw[a:b]+"\n"
        a=raw.index("        if !output.status.success()")
        b=raw.index("\n    })();",a)
        stub=(Path(__file__).parent/"fetch_ref.rs").read_text()
        assert 'app.join("data/Cargo.toml").is_file()' in raw and '.arg("--drawers")' in raw
        data+=stub.replace("        // ORIGINAL_RESULT",raw[a:b])
    wrappers=(adapter/"canvas_live.rs").read_text() if probe else raw
    for name in ("app_canvas", "resident_canvas"):
        start=wrappers.index("pub(crate) fn "+name+"(")
        data+="\n"+wrappers[start:wrappers.index("\n}",start)+2]+"\n"
    data+=(Path(__file__).parent/"entry.rs").read_text()
    data+="\n"+(Path(__file__).parent/"fetch.rs").read_text()
    (examples/"at_draw_body.in").write_text(data+"\n")

def worker_calls(body):
    return (body.replace("std::env::var_os(", "crate::draw_env(")
                .replace("exact_engine_carrier::built_drawing", "crate::built_drawing"))

def worker_inputs(app, examples, probe=False):
    contents=(Path(__file__).parent / "worker.rs").read_text()
    if probe:
        contents="use canvas::drawing_worker;\n"+contents
    else:
        source=(app/"src/selection/canvas.rs").read_text()
        start=source.index("pub(crate) fn drawing_worker(")
        contents=worker_calls(source[start:source.index("\n}",start)+2])+"\n"+contents
    (examples/"at_worker.in").write_text(contents)

def conflict_inputs(app, examples):
    tests=(app/"src/build/pan_tests.rs").read_text()
    plans=[]
    for chunk in tests.split("    let plan = contract::compile(")[1:]:
        plans.append("contract::compile("+chunk[:chunk.index(".unwrap();")]+".unwrap()")
    assert len(plans)==2
    (examples/"at_pan_inputs.in").write_text("{\n" + "".join(
        f"    let p={expr};pan_record(&p);transform_record(&p);ruling_record(&p);\n" for expr in plans)+"}\n")
    (examples/"at_conflicts.in").write_bytes((Path(__file__).parent/"conflicts.rs").read_bytes())
