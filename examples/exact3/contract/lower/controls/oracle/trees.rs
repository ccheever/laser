#[test]
fn trees() {
    use contract_types::Scope;
    use exact_plan::builder::PlanBuilder;
    use std::collections::BTreeMap;
    let file = contract_syntax::parse("component App\n  view\n    text \"A\"\n").unwrap();
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    // CONSTRUCT
    let scope = Scope::default();
    for kind in [
        "text", "email", "password", "search", "tel", "url", "number", "range", "date", "NUMBER",
        "Tel", " number", "numbers",
    ] {
        for ty in [kind.to_owned(), format!("{kind}x")] {
            for appearance in [
                None,
                Some("none"),
                Some("auto"),
                Some("textfield"),
                Some("bogus"),
            ] {
                let mut attrs = vec![a("type", &ty, 340)];
                if let Some(value) = appearance {
                    attrs.push(a("appearance", value, 342));
                }
                let _ = l.field_appearance("input", &attrs, sp(343), &mut vec![]);
            }
        }
    }
    for word in ["switch", "multiple", "other"] {
        for kind in [None, Some("file"), Some("checkbox")] {
            let mut b = vec![];
            let _ = l.control_word(
                "input",
                &Expr::Ident(word.into(), sp(51)),
                kind,
                &[],
                &mut b,
            );
            let e = l.b.constant(&exact_plan::Value::Bool(true));
            b.push(crate::prop_row(
                exact_kernel_style::PropId::Checked,
                e,
                true,
            ));
            let _ = controls::derived_rows(&mut b);
        }
    }
    let words = elem("text", vec![], vec![], 1);
    let cancel = elem(
        "button",
        vec![a("commandfor", "id", 3), a("command", "close", 4)],
        vec![],
        2,
    );
    let action = elem(
        "button",
        vec![
            a("commandfor", "id", 6),
            a("command", "close", 7),
            a("press", "x", 8),
        ],
        vec![],
        5,
    );
    let field = elem("input", vec![], vec![], 9);
    let bad = elem("column", vec![], vec![], 11);
    let absent = elem("button", vec![], vec![], 12);
    let invalid = elem("button", vec![a("press", "x", 14)], vec![], 13);
    let alt = |a: Node, b: Node| Node::When {
        tag: 0,
        cond: Expr::Bool(true, sp(15)),
        then: vec![a],
        otherwise: vec![b],
        span: sp(16),
    };
    let each = |x: Node| Node::Each {
        tag: 0,
        var: "x".into(),
        index: None,
        list: Expr::None(sp(17)),
        key: Expr::None(sp(18)),
        body: vec![x],
        span: sp(19),
    };
    let other = elem("input", vec![], vec![], 20);
    let back = elem(
        "button",
        vec![a("commandfor", "id", 22), a("command", "close", 23)],
        vec![],
        21,
    );
    for nodes in [
        vec![],
        vec![words.clone()],
        vec![words.clone(), cancel.clone()],
        vec![words.clone(), action.clone(), cancel.clone()],
        vec![
            words.clone(),
            words.clone(),
            field.clone(),
            cancel.clone(),
            action.clone(),
        ],
        vec![field.clone()],
        vec![words.clone(), field.clone(), other.clone()],
        vec![words.clone(), each(field.clone())],
        vec![
            words.clone(),
            alt(field.clone(), other.clone()),
            action.clone(),
            cancel.clone(),
        ],
        vec![words.clone(), alt(cancel.clone(), back.clone())],
        vec![words.clone(), each(cancel.clone())],
        vec![words.clone(), bad],
        vec![absent],
        vec![invalid],
        vec![cancel.clone(), back],
        vec![
            words.clone(),
            cancel.clone(),
            action.clone(),
            action.clone(),
            action.clone(),
        ],
        vec![words.clone(), action.clone(), field.clone()],
        vec![words.clone(), each(action.clone()), cancel.clone()],
    ] {
        let mut attrs = vec![a("role", "alertdialog", 31), a("id", "id", 32)];
        for c in ["any", "none", "foo", "closerequest"] {
            let _ = l.check_menu_shapes("dialog", &attrs, &nodes, sp(30));
            attrs.push(a("closedby", c, 33));
        }
        let _ = l.check_menu_shapes("hr", &[], &nodes, sp(30));
        for label in ["aria-label", "display", "x"] {
            let _ = l.alert_parts("dialog", &[a(label, "hello", 42)], &nodes, true, sp(41), 0);
        }
    }
    for prop in ["width", "margin", "align-self", "position", "x"] {
        let child = elem("text", vec![a(prop, "x", 191)], vec![], 192);
        let _ = l.alert_parts(
            "dialog",
            &[a("aria-label", "Title", 193)],
            &[child, cancel.clone()],
            true,
            sp(194),
            0,
        );
    }
    for level in [
        "1",
        "2",
        "3",
        "4",
        "5",
        "-1",
        "1.5",
        "2.9999999999999996",
        "3.0000000000000004",
        "3.5",
        "3.9999999999999996",
        " 3.5 ",
        "bad",
        "?",
        "NaN",
        "inf",
        " 1 ",
        "a?b",
    ] {
        let mut attrs = vec![a("role", "heading", 52), a("aria-level", level, 53)];
        for value in [Expr::None(sp(55)), Expr::Str("x".into(), sp(56))] {
            let _ = l.heading_style("text", &attrs, &scope, 0, &mut vec![]);
            let mut font = a("font", "x", 54);
            font.value = value;
            attrs.push(font);
        }
        let _ = l.heading_style("text", &attrs, &scope, 0, &mut vec![]);
    }
    let _ = l.heading_style("text", &[a("role", "heading", 52)], &scope, 0, &mut vec![]);
    let label = elem("text", vec![], vec![], 101);
    for command in [
        "close",
        "show-modal",
        "show-popover",
        "toggle-popover",
        "toggle-popover ",
        "hide-popover",
        "TOGGLE-POPOVER",
        "",
        "?",
    ] {
        let attrs = [a("commandfor", "id", 102), a("command", command, 103)];
        let _ = l.check_native_button(&attrs, std::slice::from_ref(&label), sp(100));
        let _ = l.check_native_button(&attrs, &[], sp(100));
    }
    let mut image = elem("image", vec![], vec![], 102);
    for source in [
        "symbol:add",
        "symbol:sf/a",
        "symbol:sf/",
        "symbol:bad",
        "a.png",
        "symbol:icon|foo",
        "symbol:arrow_back_ios",
    ] {
        if let Node::Element { positional, .. } = &mut image {
            positional[0] = Expr::Str(source.into(), sp(103));
        }
        for name in [
            "classX",
            "width",
            "role",
            "color",
            "-exact-tint-color",
            "font-weight",
            "testId",
        ] {
            let mut n = image.clone();
            if let Node::Element { attrs, .. } = &mut n {
                *attrs = vec![a(name, "x", 104)]
            }
            let _ = l.check_native_button(&[], &[n], sp(100));
        }
        let _ = l.check_native_button(&[a("aria-label", "x", 105)], &[image.clone()], sp(100));
        let _ = l.check_native_button(&[], &[image.clone()], sp(100));
    }
    for (name, v) in [
        ("href", "x"),
        ("type", "submit"),
        ("type", "button"),
        ("role", "x"),
        ("role", "button"),
        ("glassGroup", "x"),
        ("display", "block"),
        ("align-items", "left"),
        ("flex-direction", "x"),
        ("buttonStyle", "?"),
        ("buttonStyle", "bad"),
        ("buttonStyle", "filled"),
        ("background", "red"),
        ("toggle", "?"),
        ("change", "?"),
        ("transition", "?"),
        ("transition", "height 1s"),
        ("animation", "bad 1s"),
        ("animation", "?"),
        ("font-size", "20"),
        ("commandfor", "foo"),
        ("padding", "2"),
    ] {
        let _ = l.check_native_button(&[a(name, v, 200)], std::slice::from_ref(&label), sp(100));
    }
    l.keyframes
        .insert("fade".into(), vec![exact_motion::Property::Opacity]);
    l.keyframes
        .insert("grow".into(), vec![exact_motion::Property::Height]);
    for name in ["animation", "-exact-exit-animation", "transition"] {
        for token in [
            "fade 1s",
            "fade 1s, grow 1s",
            "grow 1s",
            "height 2s",
            "opacity 2s",
            "translate 2s, rotate 1s",
            "scale 1s, height 1s",
            "all 2s",
            "none",
            "unknown 1s",
            "?",
        ] {
            let _ = l.check_native_button(
                &[a(name, token, 203)],
                std::slice::from_ref(&label),
                sp(204),
            );
        }
    }
    l.keyframes.clear();
    let badge = elem("box", vec![], vec![label.clone()], 106);
    for nodes in [
        vec![],
        vec![badge.clone()],
        vec![badge.clone(), badge.clone()],
        vec![badge.clone(), label.clone()],
        vec![alt(label.clone(), image.clone())],
        vec![each(label.clone())],
        vec![label.clone(); 3],
        vec![image.clone(); 2],
        vec![label.clone(), image.clone()],
        vec![elem("text", vec![a("width", "x", 107)], vec![], 108)],
        vec![elem("text", vec![], vec![label.clone()], 109)],
    ] {
        for attrs in [
            vec![],
            vec![a("role", "tab", 110), a("aria-controls", "x", 111)],
        ] {
            let _ = l.check_native_button(&attrs, &nodes, sp(100));
        }
    }
    for pos in [
        vec![],
        vec![Expr::None(sp(120))],
        vec![Expr::Str(" ".into(), sp(121))],
    ] {
        let mut n = label.clone();
        if let Node::Element { positional, .. } = &mut n {
            *positional = pos;
        }
        let _ = l.check_native_button(&[], &[n], sp(100));
    }
    for name in [
        "background-color",
        "background-image",
        "border-width",
        "border-style",
        "border-radius",
        "border-color",
        "padding",
        "width",
        "accent-color",
        "display",
        "other",
        "href",
        "buttonStyle",
        "class",
    ] {
        let attrs = [a(name, "x", 321)];
        let face = elem("text", vec![a("font-size", "20", 322)], vec![], 323);
        let radio = elem(
            "button",
            vec![a("role", "radio", 324), a(name, "x", 325)],
            vec![],
            326,
        );
        let group = [a("role", "radiogroup", 327)];
        for nodes in [
            vec![radio.clone()],
            vec![each(radio.clone())],
            vec![alt(label.clone(), radio.clone())],
            vec![label.clone()],
        ] {
            let _ = l.painted_radio_group(&group, &[], &nodes, sp(328));
            let _ = l.painted_radio_group(&group, &[a("appearance", "auto", 329)], &nodes, sp(328));
        }
        for site in [false, true] {
            l.sites = site.then(|| Sites::declared(file, ex, CaptureSites::Mapped));
            for own in [
                vec![],
                vec![a("appearance", "none", 330)],
                vec![a("appearance", "auto", 331)],
                vec![a("appearance", "?", 332)],
                vec![a("buttonStyle", "filled", 333)],
            ] {
                for nodes in [
                    vec![face.clone()],
                    vec![label.clone()],
                    vec![field.clone()],
                    vec![],
                ] {
                    for ctx in [None, Some("a container")] {
                        let _ = l.button_appearance("button", &attrs, &own, &nodes, ctx, sp(334));
                    }
                }
            }
        }
        l.sites = None;
    }
    for id in (0..256)
        .filter_map(exact_kernel_style::StyleId::from_bit)
        .filter(|id| fields::disables(*id))
    {
        let name = crate::vocab::style_longhand(id).unwrap();
        let row = a(name, "x", 340);
        let _ = l.button_appearance(
            "button",
            &[],
            std::slice::from_ref(&row),
            &[],
            None,
            sp(341),
        );
        for v in ["auto", "none", "textfield", "bad"] {
            let e = l.fixed(true, "x");
            let mut rows = vec![crate::style_row(id, e, true)];
            let _ = l.field_appearance(
                "input",
                &[a("appearance", v, 342), row.clone()],
                sp(343),
                &mut rows,
            );
        }
    }
}
