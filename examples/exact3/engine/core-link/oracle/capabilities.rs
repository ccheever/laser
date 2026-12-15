use super::{link, projection::*};
use exact_plan::{asm::Asm, *};

fn paint(p: &Plan) {
    let (q, rows) = raw_layers(p);
    let flags = [
        link::plan_uses_box_shadow(p),
        link::plan_uses_gradient(p),
        link::plan_uses_translate(p),
        link::plan_uses_animations(p),
    ];
    let ids = link::animation_bindings(p).map(|b| b.0).collect::<Vec<_>>();
    let press = link::press_feedback_bindings(p)
        .map(|b| b.0)
        .collect::<Vec<_>>();
    println!(
        "{}",
        serde_json::json!([
            "layers",
            rows,
            q.a,
            q.text,
            flags,
            ids,
            press,
            link::plan_uses_press_feedback(p)
        ])
    );
}

pub fn cases() {
    for (actions, view) in [
        ("", "text \"copyText\""),
        ("  action copy:\n    copyText(\"hi\")\n", "text \"Quiet\""),
        (
            "  action copy:\n    copyText(\"hi\")\n",
            "button \"Copy\" press=copy",
        ),
    ] {
        let p =
            contract::compile(&format!("component App:\n{actions}  view:\n    {view}\n")).unwrap();
        let emitted = link::emit_uikit(&p, false, false, false, false).unwrap();
        let answer = emitted
            .split_once("clipboard: ")
            .unwrap()
            .1
            .split_once(',')
            .unwrap()
            .0;
        let mut counts = vec![];
        exact_core_plan::any_command(&p, |name, argc| {
            if name == "copyText" {
                counts.push(argc)
            }
            false
        });
        println!(
            "{}",
            serde_json::json!([
                "clipboard",
                p.modules
                    .iter()
                    .any(|r| exact_core_plan::clipboard_module(&p, r)),
                p.strings.iter().any(|s| s == "copyText"),
                p.module_named("copyText").is_some(),
                counts,
                answer
            ])
        );
    }
    let mut p=contract::compile("component App:\n  action copy:\n    copyText(\"hi\")\n  view:\n    button \"Copy\" press=copy\n").unwrap();
    for name in [
        "focus",
        "blur",
        "setScheme",
        "openWindow",
        "hideWindow",
        "exitFullscreen",
        "setWindowOpacity",
        "scrollBy",
        "scrollIntoView",
        "focusX",
        "copyText",
        "",
    ] {
        let id = StrId(size(p.strings.len()));
        p.strings.push(name);
        for argc in [0, 1, 2, 3, 4, 5, 6, 7, 8, 65535] {
            let mut asm = Asm::new();
            asm.command(id, argc);
            let bytes = asm.finish();
            let offset = size(p.code.len());
            p.code.to_mut().extend_from_slice(&bytes);
            p.actions[0].body = Code {
                offset,
                len: size(bytes.len()),
            };
            let flags = [
                link::plan_uses_element_scroll(&p),
                link::plan_uses_field_commands(&p),
                link::plan_uses_window_commands(&p),
                link::plan_uses_host_commands(&p),
                link::plan_uses_set_scheme(&p),
                link::plan_uses_open_window(&p),
            ];
            println!(
                "{}",
                serde_json::json!(["command", name, argc, flags, id.0, bytes])
            );
            if (name == "copyText" || name == "focus") && argc <= 2 {
                for raw in [
                    r#"null"#,
                    r#"{"grants":"clipboard.write"}"#,
                    r#"{"grants":[]}"#,
                    r#"{"grants":[["clipboard.write"],false]}"#,
                    r#"{"grants":["clipboard.write"]}"#,
                    r#"{"grants":[0,"clipboard.write","extra"]}"#,
                    r#"{"grants":["clipboard.write"],"grants":[]}"#,
                    r#"{"grants":[],"gr\u0061nts":["clipboard.\u0077rite"]}"#,
                ] {
                    let input = serde_json::from_str(raw).unwrap();
                    let answer = link::clipboard_writer(&p, &input);
                    println!(
                        "{}",
                        serde_json::json!([
                            "grant",
                            exact_core_plan::clipboard_writer_required(&p),
                            if name == "copyText" {
                                vec![argc]
                            } else {
                                vec![]
                            },
                            raw,
                            answer
                        ])
                    );
                }
            }
        }
    }
    let mut p = Plan::default();
    for word in [
        "none",
        "initial",
        " UNSET\n",
        "\u{2003}NoNe\u{a0}",
        "",
        "foo",
        "nonex",
        "none!",
        "😀",
        "open",
        "number",
        "null",
        "-1",
        "0",
        "1",
        "0.999999",
        "0.9999999",
        "1.0001",
        "1.0e99",
        "nan",
        "INF",
        " 0.5 ",
    ] {
        let id = StrId(size(p.strings.len()));
        p.strings.push(word);
        let mut asm = Asm::new();
        match word {
            "open" => asm.load_slot(SlotsId(0)),
            "number" => asm.number(4.0),
            "null" => asm.simple(Opcode::None),
            _ => asm.str(id),
        };
        let bytes = asm.finish();
        let offset = size(p.code.len());
        p.code.to_mut().extend_from_slice(&bytes);
        p.bindings.to_mut().clear();
        let mut all = Vec::new();
        for id in [
            57, 141, 60, 158, 179, 111, 142, 110, 143, 144, 212, 213, 215,
        ] {
            for kind in [BindingKind::Style, BindingKind::Prop] {
                let b = BindingsRow {
                    kind,
                    id,
                    expr: Code {
                        offset,
                        len: size(bytes.len()),
                    },
                    written: true,
                };
                p.bindings.to_mut().push(b);
                if word == "foo" {
                    paint(&p);
                }
                all.push(b);
                p.bindings.to_mut().clear();
            }
        }
        *p.bindings.to_mut() = all;
        paint(&p);
    }
}
