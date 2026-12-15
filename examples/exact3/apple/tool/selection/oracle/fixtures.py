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
