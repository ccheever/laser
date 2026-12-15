#[cfg(test)]
pub(crate) fn command_vectors(rows: &mut Vec<serde_json::Value>) {
    use serde_json::json;
    let compiled = contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    for bits in [
        0u32, 1, 3, 7, 11, 17, 49, 81, 145, 257, 513, 1025, 4097, 65536, 131072, 262143,
    ] {
        let plan = Plan::new(&compiled);
        let bit = |i: u32| bits & (1 << i) != 0;
        let sel = Selection {
            browser: bit(0),
            dialog: bit(1),
            close_dialog: bit(2),
            defer_dialog: bit(3),
            focus: bit(4),
            select_text: bit(5),
            reveal: bit(6),
            geometry: bit(7),
            blur: bit(8),
            event_commands: bit(9),
            module_command: bit(10),
            scheme: bit(11),
            root_font: bit(12),
            window: bit(13),
            open_window: bit(14),
            activation_gated_handler: bit(15),
            post_message: bit(16),
            game_message: bit(17),
        };
        rows.push(json!(["commands_ordered", [bits], sel.ordered()]));
        assert!(plan.facts.commands.set(sel).is_ok());
        rows.push(json!(["commands_enabled", [bits], enabled(&plan)]));
        rows.push(json!(["commands_browser", [bits], browser(&plan)]));
        for scoped in [false, true] {
            plan.facts.scoped_dialog.set(scoped);
            rows.push(json!([
                "commands_transactional",
                [bits, scoped as u32],
                transactional(&plan)
            ]));
            for popovers in [false, true] {
                let input = TURN_MARKERS.join("\x01");
                let template = turn_template(&plan, &input, popovers).unwrap();
                if bits == 0 || bits == 3 || bits == 7 {
                    rows.push(json!([
                        "patch",
                        [1, bits, scoped as u32, popovers as u32, input],
                        template
                    ]));
                }
                for (i, hook) in template.split('\x01').enumerate() {
                    rows.push(json!([
                        "commands_turn",
                        [bits, scoped as u32, popovers as u32, i],
                        hook
                    ]));
                }
                let dev = popovers;
                let body = wire(&plan, "run()".into(), dev, popovers, false).unwrap();
                rows.push(json!([
                    "commands_emit",
                    [bits, scoped as u32 + 48 * dev as u32, "run()"],
                    body
                ]));
            }
        }
    }
    for popovers in [false, true] {
        rows.push(json!([
            "commands_helper",
            [popovers as u32],
            stack(&HELPER, popovers)
        ]));
    }
    let p = Plan::new(&compiled);
    for (i, anchor) in TURN_MARKERS.iter().enumerate() {
        rows.push(json!(["anchor", [1, i], anchor]));
    }
    for (code, name, args) in [
        (20, "setScheme", vec![]),
        (21, "setMode", vec![]),
        (22, "openWindow", vec![]),
        (24, "copyText", vec!["a"]),
        (25, "focus", vec![]),
        (26, "blur", vec!["a", "b"]),
        (27, "outside", vec![]),
        (28, "showModal", vec![]),
        (29, "close", vec!["x"]),
    ] {
        let args = args.into_iter().map(String::from).collect::<Vec<_>>();
        let error = lower(&p, name, &args, None).unwrap_err();
        rows.push(json!(["commands_error", [code, name, ""], error]));
    }
    for (op, name, args) in [
        (2, "setScheme", vec!["a"]),
        (3, "openWindow", vec!["a"]),
        (3, "openWindow", vec!["a", "b"]),
        (8, "focus", vec!["a"]),
        (9, "selectText", vec!["a"]),
        (10, "scrollIntoView", vec!["a", "b", "c", "d"]),
        (11, "blur", vec![]),
        (11, "blur", vec!["a"]),
        (12, "setRootFontSize", vec!["a"]),
    ] {
        let values: Vec<_> = args.iter().map(|s| s.to_string()).collect();
        let actual = lower(&p, name, &values, None).unwrap();
        let v = |i: usize| args.get(i).copied().unwrap_or("");
        rows.push(json!([
            "commands_call",
            [op, args.len(), 0, 0, name, v(0), v(1), v(2), v(3)],
            actual
        ]));
    }
}
