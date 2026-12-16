include!(concat!(
    env!("RUST_TREE"),
    "/apple/tool/tests/navigation/applier_helpers.rs"
));

fn hex(s: &str) -> String {
    s.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let applier = include_str!(concat!(env!("RUST_TREE"), "/apple/swift/Applier.swift"));
    let app = include_str!(concat!(env!("RUST_TREE"), "/apple/swift/App.swift"));
    let mut seed = 371u32;
    for (name, f, source, start, end) in [
        (
            "animation",
            extract_applier_animation_helpers as fn(&str) -> String,
            applier,
            "#if NAVIGATION || ALERTS\n",
            "\n#endif\nfinal class SessionView:",
        ),
        (
            "departing",
            extract_applier_departing_methods,
            applier,
            "    func clearDepartingLayers() {",
            "\n  #else\n    @inline(__always) func clearDepartingLayers()",
        ),
        (
            "scene",
            extract_scene_content,
            app,
            "  final class SceneContent: UIView {",
            "\n#endif",
        ),
    ] {
        let mut cases = vec![
            source.to_string(),
            String::new(),
            end.into(),
            start.into(),
            format!("{start}{end}"),
        ];
        for _ in 0..4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let payload = "λ🌲".repeat((seed % 13) as usize);
            cases.push(format!("{end}{start}{payload}{start}{end}{end}"));
        }
        for input in cases {
            let output = match std::panic::catch_unwind(|| f(&input)) {
                Ok(s) => hex(&s),
                Err(e) => {
                    let msg = e.downcast_ref::<String>().unwrap();
                    match msg.as_str() {
                        "#if NAVIGATION || ALERTS animation helper block in Applier.swift"
                        | "clearDepartingLayers in Applier.swift"
                        | "SceneContent in App.swift" => "-1".into(),
                        "closing #endif before SessionView in Applier.swift"
                        | "end of NAVIGATION || ALERTS departing methods in Applier.swift"
                        | "closing #endif for SceneContent" => "-2".into(),
                        _ => panic!("unexpected panic: {msg}"),
                    }
                }
            };
            println!("{name}\t{}\t{output}", hex(&input));
        }
    }
}
