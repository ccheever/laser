use crate::*;
use contract_syntax::{Attr, Expr, Node, Span};
fn sp(n: u32) -> Span {
    Span::at(n, n + 1, n + 3, 4)
}
fn a(name: &str, value: &str, n: u32) -> Attr {
    let span = sp(n);
    let value = match value {
        "?" => Expr::Ident("x".into(), span),
        "a?b" => Expr::Ternary(
            Box::new(Expr::Bool(true, span)),
            Box::new(Expr::Ident("a".into(), span)),
            Box::new(Expr::Ident("b".into(), span)),
            span,
        ),
        _ => Expr::Str(value.into(), span),
    };
    Attr {
        name: name.into(),
        value,
        written: true,
        span,
    }
}
#[test]
fn placements() {
    for s in [
        "?",
        "",
        "status",
        "dock",
        "edit",
        "file dock separator",
        "dock file file",
        "dock dock",
        "separator",
        "none separator",
        "status dock",
        "dock status",
        "file unknown",
        "menu(",
        "menu()",
        "menu(File)",
        "menu( Foo)",
        "menu(Foo )",
        "menu(A B) dock",
        "menu(A B)dock",
        "menu(a(b)",
        "menu(b\u{85}c)",
        "menu(開く)\u{3000}separator",
        "\u{a0}help  ",
        "window",
        "about",
        "app",
        "view",
        "go",
    ] {
        for tag in ["button", "text"] {
            let _ = menus::check_menu_placement(tag, &a("-exact-menu", s, 1));
        }
    }
    for s in [
        "",
        "?",
        "close-all",
        "zoom\tmerge-all-windows",
        "zoom \u{2002}find",
        "zoom foo",
        "show-tab-bar back forward develop",
        "status-quit",
        "status",
    ] {
        for root in [true, false] {
            let _ = menus::check_menu_remove(&[a("-exact-menu-remove", s, 2)], root);
        }
    }
    for k in [
        "?",
        "",
        "close-window=none",
        "close-window=none close-window=none",
        "x=Meta+B",
        "a",
        "close-window=Meta+B close-window=Meta+C",
    ] {
        for root in [true, false] {
            let _ = menus::check_menu_keys(&[a("-exact-menu-keys", k, 2)], root);
        }
    }
    for key in (0..=40).chain([99, 100, 123, 350, 399, 400, 999]) {
        for mods in ["Meta", "Meta+Alt", "Control+Shift"] {
            let _ = menus::check_menu_keys(
                &[a(
                    "-exact-menu-keys",
                    &format!("close-window={mods}+F{key}"),
                    3,
                )],
                true,
            );
        }
    }
    for chord in [
        "Meta+Alt+Space",
        "Meta+Shift+Space",
        "Meta+A",
        "Meta+Meta+B",
        "Control+F",
        "Alt+Meta+T",
        "Meta+Alt+Shift+Q",
        "Meta+Shift+W",
        "Meta+Shift+=",
        "Meta+Shift+;",
        "Meta+Shift+/",
        "Meta+Shift+3",
        "Control+Meta+Shift+4",
        "Meta+Control+S",
        "Meta+Alt+Escape",
        "Meta+Plus",
        "Meta++",
        "Meta+Shift++",
        "Meta+Tab",
        "Meta+Space",
        "Meta+Delete",
        "Meta+F0",
        "Meta+F01",
        "Meta+F1",
        "Meta+F10",
        "Meta+F35",
        "Meta+F36",
        "Meta+F99",
        "Meta+F1a",
        "Meta+",
        "Meta+é",
        "Meta+xy",
        "bad+Meta+Y",
    ] {
        let _ = menus::check_menu_keys(
            &[a("-exact-menu-keys", &format!("close-window={chord}"), 3)],
            true,
        );
    }
}
#[test]
fn implied() {
    let bg = [a("background", "red", 5)];
    let _ = popover_surface::implied(
        &[
            a("popover", "auto", 2),
            a("class", "?", 3),
            a("class", "string", 4),
        ],
        sp(1),
        &|_| Some(&bg),
    );
    for tag in ["dialog", "button", "text"] {
        for key in ["popovertarget", "commandfor", "id"] {
            let attrs = [a(key, "xyz", 2), a("role", "alertdialog", 3)];
            let _ = menus::check_invoker(tag, &attrs);
            for alert in [true, false] {
                let _ = menus::implied_closedby(tag, &attrs, sp(1), alert);
            }
        }
    }
    for name in [
        "background",
        "background-color",
        "background-clip",
        "background-attachment",
        "box-shadow",
        "border",
        "border-width",
        "border-radius",
        ":active background-color",
        ":bad border",
        "color",
        "alertPart",
        "defaultSurface",
        "popover",
    ] {
        for written in [true, false] {
            let mut row = a(name, "red", 2);
            row.written = written;
            let attrs = [a("popover", "auto", 3), row.clone()];
            let _ = alert_parts::check_authored(&attrs);
            let _ = popover_surface::check_authored(&attrs);
            let _ = popover_surface::implied(&attrs, sp(1), &|_| None);
            for class in ["?", "a?b"] {
                for mask in 0..4 {
                    let rows = std::slice::from_ref(&row);
                    let _ = popover_surface::implied(
                        &[a("popover", "auto", 3), a("class", class, 4)],
                        sp(1),
                        &|n| {
                            if mask & (if n == "b" { 2 } else { 1 }) != 0 {
                                Some(rows)
                            } else {
                                None
                            }
                        },
                    );
                }
            }
        }
    }
    for part in ["tipImage", "tipMessage", "tipDone", "other"] {
        for v in ["?", "bad", "symbol:sf/a", ""] {
            let mut attrs = vec![a(part, v, 2)];
            for x in ["tip", "id", "x"] {
                let _ = tips::check(&mut cx::LowerCx::default(), &attrs, sp(1));
                attrs.push(a(x, "a", u32::try_from(attrs.len()).unwrap() + 2));
            }
        }
    }
}
#[test]
fn control_cases() {
    use controls::*;
    use exact_kernel_style::NodeType;
    for tag in [
        "option", "select", "input", "textarea", "button", "link", "progress", "iframe", "x",
    ] {
        for parent in [None, Some("select"), Some("header")] {
            let _ = check_nesting(tag, parent, sp(1));
        }
        for name in [
            "checked",
            "name",
            "rows",
            "maxlength",
            "type",
            "select",
            "rel",
            "buttonStyle",
            "-exact-corner-style",
            "multiple",
            "accept",
            "capture",
            "aria-valuenow",
            "max",
            "width",
            "glassGroup",
            "springload",
            "draggable",
            "dropAccept",
            "dropReject",
        ] {
            let attrs = [a(name, "x", 2)];
            for native in [true, false] {
                let _ = control(tag, &attrs, native);
            }
            let _ = check_progress(tag, &attrs, &[]);
            let _ = check_zero_size(tag, &attrs, &[], sp(1));
            for kind in [NodeType::Text, NodeType::View] {
                let _ = check_material_placement(tag, kind, &attrs);
                let _ = check_link_interactions(tag, kind, &attrs);
            }
        }
        let _ = check_progress(tag, &[], &[Node::Empty(sp(42))]);
    }
    for kind in [
        "?",
        "a?b",
        "CHECKBOX",
        "radio",
        "Range",
        "TIME",
        "date",
        "datetime-local",
        "FILE",
        "IMAGE",
        "email",
        "x",
    ] {
        for other in ["x", "name", "checked", "multiple", "capture", "accept"] {
            let _ = control("input", &[a("type", kind, 3), a(other, "?", 4)], false);
        }
    }
    for token in [
        "",
        "image/*",
        "video/*",
        "*/*",
        ".TXT",
        "Audio/*",
        "text/plain,video/*",
        "a",
        "*",
        "/",
        "/*",
        "a,b",
        ".foo, IMAGE/a, BAD",
    ] {
        let _ = control(
            "input",
            &[a("type", "file", 3), a("accept", token, 4)],
            false,
        );
    }
    for request in ["detail", "foo", "?"] {
        for aria in ["", "?", "abc"] {
            for parent in [None, Some("header")] {
                let _ = check_search_results(
                    "input",
                    parent,
                    &[
                        a("type", "search", 3),
                        a("aria-controls", aria, 4),
                        a("searchResultsPlacement", request, 5),
                    ],
                );
            }
        }
    }
    for s in [
        "backgroundMaterial",
        "backdrop-filter",
        "overflow",
        "glassInteractive",
    ] {
        for kind in [
            NodeType::Image,
            NodeType::View,
            NodeType::List,
            NodeType::Video,
            NodeType::Canvas,
        ] {
            let _ =
                check_material_placement("x", kind, &[a(s, "auto", 1), a("glassGroup", "x", 2)]);
        }
    }
    for ty in [
        "x-exact/abc",
        "x-exact/",
        "x-exact/*",
        "?",
        "bad",
        "x-exact/0+._-A",
    ] {
        let _ = check_link_interactions(
            "link",
            NodeType::View,
            &[a("drop", "?", 2), a("dropAccept", ty, 3)],
        );
    }
    for key in ["dropAccept", "dropReject"] {
        let _ = check_link_interactions("link", NodeType::View, &[a(key, "x-exact/test", 2)]);
        let _ = check_link_interactions(
            "link",
            NodeType::View,
            &[
                a("drop", "?", 1),
                a("dropAccept", "x-exact/test", 2),
                a(key, "x-exact/test", 3),
                a("dropReject", "x-exact/test", 4),
            ],
        );
    }
    let _ = check_link_interactions(
        "link",
        NodeType::Pressable,
        &[
            a("href", "x", 1),
            a("draggable", "?", 2),
            a("dataTransfer", "?", 3),
        ],
    );
    let _ = control(
        "button",
        &[a("role", "search", 2), a("aria-controls", "x", 3)],
        false,
    );
}
fn elem(tag: &str, attrs: Vec<Attr>, children: Vec<Node>, n: u32) -> Node {
    Node::Element {
        tag: tag.into(),
        attrs,
        children,
        span: sp(n),
        positional: vec![Expr::Str("title".into(), sp(n + 1000))],
        instance: 0,
    }
}
#[test]
fn notes_fields() {
    for name in [
        "placeholderColor",
        "placeholder-color",
        "-exact-placeholder-color",
        "placeholderTextColor",
        "::placeholder color",
        "::placeholder font",
        "::placeholder ",
        "hint",
    ] {
        let _ = fields::placeholder_hint(name);
        for (t, c) in [
            ("input", None),
            ("input", Some("radio")),
            ("input", Some("field")),
            ("text", None),
            ("textarea", None),
        ] {
            let _ = fields::placeholder_refusal(name, t, c);
        }
    }
    for value in ["textfield", "none", "?"] {
        let _ = fields::textfield_elsewhere(&[a("appearance", value, 3)]);
    }
    for id in (0..256).filter_map(exact_kernel_style::StyleId::from_bit) {
        let _ = fields::disables(id);
    }
    for tag in ["canvas", "button", "column"] {
        for native in [true, false] {
            for menu in [true, false] {
                let _ = controls::button_context(tag, native.then_some("button"), menu);
                for parent in [
                    None,
                    Some(menu_rows::Parent::Section),
                    Some(menu_rows::Parent::Popover),
                ] {
                    for attr in [
                        a("role", "group", 1),
                        a("popover", "auto", 2),
                        a("role", "menu", 3),
                    ] {
                        let _ = menu_rows::Parent::step(
                            parent,
                            tag,
                            native.then_some("button"),
                            menu,
                            &[attr],
                        );
                    }
                }
            }
        }
    }
    for role in ["menu", "alertdialog", "?", "group"] {
        let target = elem(
            "box",
            vec![a("popover", "auto", 2), a("id", "a", 3), a("role", role, 4)],
            vec![],
            1,
        );
        for cmd in [
            "show-popover",
            "toggle-Popover",
            "close",
            "hide",
            "?",
            "toggle",
        ] {
            for key in ["commandfor", "popovertarget"] {
                let b = elem(
                    "button",
                    vec![
                        a(key, "a", 7),
                        a("command", cmd, 8),
                        a("popovertargetaction", cmd, 9),
                    ],
                    vec![],
                    6,
                );
                let m = elem(
                    "box",
                    vec![a("role", "menu", 11), a("popover", "auto", 12)],
                    vec![b],
                    10,
                );
                menu_rows::notes(&[m, target.clone()], &mut vec![]);
            }
        }
    }
}
#[test]
fn edits() {
    let mut mixed = a("type", "", 1);
    mixed.value = Expr::Ternary(
        Box::new(Expr::Bool(true, sp(2))),
        Box::new(Expr::Str("TEXT".into(), sp(3))),
        Box::new(Expr::Ident("x".into(), sp(4))),
        sp(1),
    );
    let _ = controls::canonical_type_attrs("input", &[mixed]);
    for tag in ["input", "x", "progress"] {
        for v in ["TEXT", "FILE", "é", "a?b", "?", "file"] {
            let _ = controls::canonical_type_attrs(tag, &[a("type", v, 1)]);
        }
        for name in ["value", "min", "max", "step", "aria-valuemin", "other"] {
            for v in [
                Expr::Number(12.5, sp(2)),
                Expr::Ident("v".into(), sp(2)),
                Expr::Unary(
                    contract_syntax::UnOp::Neg,
                    Box::new(Expr::Number(0.01, sp(3))),
                    sp(2),
                ),
            ] {
                let mut x = a(name, "", 2);
                x.value = v;
                for c in [None, Some("range"), Some("other")] {
                    let _ = controls::range_attrs(tag, c, std::slice::from_ref(&x));
                }
            }
        }
    }
    for id in (0..256).filter_map(exact_kernel_style::StyleId::from_bit) {
        let _ = controls::native_row(id);
    }
    for k in [
        "button",
        "file",
        "checkbox",
        "radio",
        "date",
        "time",
        "datetime-local",
        "range",
        "unknown",
    ] {
        let _ = controls::tag(k, tags::tag("input").unwrap());
    }
}
#[test]
fn public_contract() {
    let _ = controls::is_badge(&elem("box", vec![], vec![], 501));
    let _ = controls::check_zero_size("button", &[], &[], sp(502));
    let _ = controls::native_tag();
    assert_eq!(
        controls::accept_tokens(" Image/PNG, .PDF"),
        ["image/png", ".pdf"]
    );
    assert!(controls::media_accept("video/*"));
    assert_eq!(Profile::default(), Profile::Web);
    assert_ne!(Profile::Web, Profile::Terminal);
}

#[test]
fn malformed_class_arms() {
    for left in [true, false] {
        let mut class = a("class", "a?b", 3);
        let Expr::Ternary(_, yes, no, _) = &mut class.value else {
            unreachable!()
        };
        **if left { yes } else { no } = Expr::Str("invalid".into(), sp(5));
        let mut attrs = vec![class];
        let implied = |rows: &[Attr]| popover_surface::implied(rows, sp(1), &|_| None);
        assert!(implied(&attrs).is_none());
        attrs.push(a("popover", "auto", 2));
        let panic = std::panic::catch_unwind(|| implied(&attrs)).unwrap_err();
        let msg = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap();
        assert!(
            msg.ends_with("class rows checked before default surface"),
            "{msg}"
        );
        for guard in ["role", "background"] {
            attrs.push(a(guard, "menu", 4));
            assert!(implied(&attrs).is_none());
            attrs.pop();
        }
    }
}

#[test]
fn menu_boundaries() {
    // All C0, DEL and C1 edges. Include the neighbors that are legal
    // inside a title, including nonbreaking space when it isn't at an end.
    for cp in (0..=32).chain(126..=161) {
        let c = char::from_u32(cp).unwrap();
        for title in [format!("menu({c})"), format!("menu(a{c}z)")] {
            let _ = menus::check_menu_placement("button", &a("-exact-menu", &title, 1));
        }
    }
    for key in (32..=127).map(|c| char::from_u32(c).unwrap()) {
        for mods in ["Meta", "Meta+Shift", "Meta+Alt", "Meta+Control"] {
            let keys = format!("close-window={mods}+{key}");
            let _ = menus::check_menu_keys(&[a("-exact-menu-keys", &keys, 2)], true);
        }
    }
}

#[test]
fn childless_dimensions() {
    for tag in ["button", "link", "text"] {
        for name in [
            "width",
            "height",
            "flex",
            "flex-grow",
            "flex-basis",
            "padding",
            "padding-top",
            "padding-right",
            "padding-bottom",
            "padding-left",
            "min-width",
            "min-height",
            "max-height",
            "max-width",
            "margin",
            "min-heightx",
        ] {
            let _ = controls::check_zero_size(tag, &[a(name, "12", 2)], &[], sp(1));
        }
    }
}

#[test]
fn segmented_picker() {
    let n = 1 << 20;
    // Force a split in a multibyte scalar, padding across two windows,
    // a token spanning windows, repeated delimiters and trailing trim.
    let first = "A".repeat(n - 1);
    let spaces = " ".repeat(n + 2);
    let list = format!("{first}開{spaces}B  ,,,{spaces} C\u{3000}");
    assert_eq!(
        controls::accept_tokens(&list),
        [
            format!("{}開{spaces}b", first.to_ascii_lowercase()),
            "c".into()
        ]
    );
    let token = format!("video/{}", "A".repeat(2 * n));
    assert!(controls::media_accept(&token));
    assert!(!controls::media_accept(&format!("{token}/")));
}
