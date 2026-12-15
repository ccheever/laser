#[cfg(test)]
#[test]
fn haptic_vectors() {
    use serde_json::json;
    for worker in [false, true] {
        for shown in [false, true] {
            let inputs = shown.then_some(super::CapturedInputs {
                clock: false,
                shown: true,
            });
            let prefix = action_prefix(None, inputs, worker);
            println!("VECTOR {}", json!(["prefix", shown, worker, prefix]));
        }
    }
    for (node, cue) in [
        ("button", r#""selection""#),
        ("button", r#""none""#),
        ("button", r#"(on ? "none" : "none")"#),
        ("button", r#"(on ? "selection" : "none")"#),
        ("text", r#""impact-light""#),
    ] {
        let plan = contract::compile(&format!(
            "component App:\n  state on = false\n  action toggle:\n    on = !on\n  view:\n    {node} \"Choose\" -exact-press-haptic={cue}\n"
        )).unwrap();
        for universal in [false, true] {
            let mut sources = Vec::new();
            let mut swift = String::new();
            let selected = link_press(&plan, universal, &mut swift, &mut sources);
            let name = sources
                .first()
                .map(|p| p.file_name().unwrap().to_str().unwrap())
                .unwrap_or("");
            assert_eq!(selected, !name.is_empty());
            println!(
                "VECTOR {}",
                json!([
                    "press",
                    universal,
                    crate::selection::press_haptics(&plan),
                    format!("{name}\0{swift}")
                ])
            );
        }
    }
}
