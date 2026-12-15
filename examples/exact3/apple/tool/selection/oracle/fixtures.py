"""Borrow private Rust decisions and the original image and native fixtures."""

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
    a = selection.index("macro_rules! presenter")
    b = selection.index("mod canvas;",a)
    (examples / "at_catalogue.in").write_text(catalogue + "\n" + selection[a:b])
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
    (examples / "at_registry_types.in").write_text(kinds+"\n")
    import re
    registry = (app / "src/registry_selection_tests.rs").read_text()
    samples = []
    for group, access in re.findall(r"emit\(\s*&\[([^\]]*)\],\s*(true|false|accessible),?\s*\)", registry):
        flags = ["false","true"] if access=="accessible" else [access]
        for flag in flags:
            samples.append(f'    registry_record(&[{group}], {flag}, 0, 0, false, false);')
    if len(samples)!=6:
        raise ValueError(f"expected all six calls from the two registry tests, got {samples}")
    (examples / "at_registry_cases.in").write_text("{\n"+"\n".join(samples)+"\n}\n")
