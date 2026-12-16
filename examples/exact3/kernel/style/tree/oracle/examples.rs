include!("tree_reference.inc");
fn words(v: &mut Vec<u8>, values: &[u32]) {
    for n in values {
        v.extend(n.to_le_bytes())
    }
}
fn list(v: &mut Vec<u8>, values: &[u32]) {
    words(v, &[values.len() as u32]);
    words(v, values)
}
fn bytes(v: &mut Vec<u8>, s: &[u8]) {
    words(v, &[s.len() as u32]);
    v.extend(s)
}
fn emit(tag: u32, v: Vec<u8>) {
    let mut raw = Vec::new();
    words(&mut raw, &[tag, v.len() as u32]);
    raw.extend(v);
    let out: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    println!("tree {out}")
}
type Step = (u32, u32, u32, Vec<u32>);
fn trace(ops: Vec<Step>) {
    let mut t = StyleTree::new();
    let mut ids = Vec::new();
    let mut v = Vec::new();
    words(&mut v, &[ops.len() as u32]);
    for (tag, id, kind, kids) in ops {
        words(&mut v, &[tag, id, kind]);
        list(&mut v, &kids);
        let result = t.apply(&[operation(tag, id, kind, &kids)]);
        let mut action = match tag {
            0 => 2,
            1 => 3,
            2 => 4,
            _ => 5,
        };
        if tag == 0 && !ids.contains(&id) {
            action = 1;
            ids.push(id)
        }
        if result.is_err() {
            action = if tag == 4 { 7 } else { 6 }
        }
        let idx = ids.iter().position(|&k| k == id).unwrap_or_default() as u32;
        words(&mut v, &[action, idx]);
        bytes(&mut v, result.err().unwrap_or_default().as_bytes());
        words(&mut v, &[ids.len() as u32]);
        for &key in &ids {
            let node = t.node_by_key(key).unwrap();
            let parent = node
                .parent
                .map_or(0, |p| 1 + ids.iter().position(|&k| k == p).unwrap() as u32);
            words(
                &mut v,
                &[
                    key,
                    node.node_type as u32,
                    parent,
                    node.is_root as u32,
                    node.is_inline_run() as u32,
                ],
            );
            list(&mut v, &node.children());
        }
        list(&mut v, &t.roots());
        list(
            &mut v,
            &t.preorder_nodes().iter().map(|n| n.id).collect::<Vec<_>>(),
        );
    }
    emit(1, v)
}
fn graph() {
    let m = u32::MAX;
    trace(vec![
        (1, 0, 0, vec![]),
        (4, m, 0, vec![]),
        (2, 19, 0, vec![]),
        (3, 0, 0, vec![99]),
        (0, 0, 1, vec![]),
        (4, 0, 0, vec![]),
        (4, 0, 0, vec![]),
        (3, 0, 0, vec![9, 9, m]),
        (0, m, 1, vec![]),
        (0, 9, 1, vec![]),
        (3, 0, 0, vec![9, m, 9]),
        (2, 9, 0, vec![]),
        (1, m, 0, vec![]),
        (4, m, 0, vec![]),
        (0, 0, 0, vec![]),
        (0, m, 2, vec![]),
    ]);
    trace(vec![
        (0, 1, 0, vec![]),
        (0, 2, 1, vec![]),
        (0, 3, 1, vec![]),
        (0, 4, 0, vec![]),
        (3, 1, 0, vec![2, 3]),
        (3, 4, 0, vec![3]),
        (4, 1, 0, vec![]),
        (4, 4, 0, vec![]),
        (3, 1, 0, vec![]),
        (3, 4, 0, vec![2, 3]),
        (3, 1, 0, vec![2]),
        (3, 4, 0, vec![]),
        (0, 1, 1, vec![]),
        (0, 2, 1, vec![]),
        (4, 2, 0, vec![]),
    ]);
    let mut ops = Vec::new();
    for id in [
        0, m, 2, 5, 7, 11, 16, 20, 31, 32, 63, 64, 127, 255, 256, 2048,
    ] {
        ops.push((0, id, id % 6, vec![]))
    }
    ops.push((
        3,
        0,
        0,
        vec![5, 7, 8, 9, m, 256, 2048, 16, 2, 11, 20, 32, 127, 255, 63],
    ));
    ops.push((4, 0, 0, vec![]));
    ops.push((3, 0, 0, vec![11, 16, 256, 7]));
    trace(ops);
    let mut seed = 0xa83d_5169_9a15_7153;
    for _ in 0..32 {
        let mut ops = Vec::new();
        for i in 0..6 {
            ops.push((0, i, next(&mut seed) % 7, vec![]))
        }
        for _ in 0..14 {
            let id = next(&mut seed) % 6;
            let op = next(&mut seed) % 7;
            let tag = if op > 4 { 3 } else { op };
            let mut kids = Vec::new();
            if tag == 3 {
                for _ in 0..next(&mut seed) % 5 {
                    kids.push(id + 1 + next(&mut seed) % (7 - id))
                }
            }
            ops.push((tag, id, next(&mut seed) % 7, kids));
        }
        trace(ops)
    }
}
fn settings() {
    for kind in [1, 2] {
        for n in [
            0.,
            -0.,
            -1.,
            f32::from_bits(1),
            f32::from_bits(16f32.to_bits() - 1),
            16.,
            17.,
            23.,
            28.,
            f32::MAX,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ] {
            let mut t = StyleTree::new();
            t.apply(&[operation(0, 1, 0, &[])]).unwrap();
            let result = if kind == 1 {
                t.set_root_font_size(n)
            } else {
                t.set_display_scale(n)
            };
            let code = if result.is_err() {
                0
            } else if kind == 1
                && !t
                    .node(1)
                    .unwrap()
                    .computed_row(StyleId::FontSize, |s| s.mask.has(StyleId::FontSize))
            {
                2
            } else {
                1
            };
            let mut v = Vec::new();
            words(&mut v, &[kind, n.to_bits(), code]);
            bytes(&mut v, result.err().unwrap_or_default().as_bytes());
            emit(2, v)
        }
    }
    let base = Rect::new(0., 0., 1., 1.);
    for (cols, rows, rects) in [
        (1, 1, vec![]),
        (1, 1, vec![base]),
        (2, 1, vec![base]),
        (1, 2, vec![base]),
        (1, 1, vec![Rect::new(-0., 0., 1., 1.)]),
        (1, 1, vec![Rect::new(2., 0., 1., 1.)]),
        (1, 1, vec![Rect::new(0., 1., 1., 1.)]),
        (1, 1, vec![Rect::new(0., 0., 2., 1.)]),
        (1, 1, vec![Rect::new(0., 0., 1., f32::NAN)]),
    ] {
        let mut t = StyleTree::new();
        t.set_segments(1, 1, vec![base]).unwrap();
        let changed = t.set_segments(cols, rows, rects.clone()).unwrap();
        let mut v = Vec::new();
        words(
            &mut v,
            &[
                cols as u32 | (rows as u32) << 8,
                rects.len() as u32,
                changed as u32,
            ],
        );
        for r in rects {
            words(
                &mut v,
                &[
                    r.x.to_bits(),
                    r.y.to_bits(),
                    r.width.to_bits(),
                    r.height.to_bits(),
                ],
            )
        }
        emit(3, v)
    }
}
fn patch(id: u32, s: StyleProps) -> StyleOp {
    StyleOp::SetStyle {
        id,
        patch: Box::new(s),
    }
}
fn prop(id: u32, prop: PropId, s: impl Into<PropValue>) -> StyleOp {
    StyleOp::SetProp {
        id,
        prop,
        value: s.into(),
    }
}
fn cascade() {
    for id in [
        StyleId::FontSize,
        StyleId::Width,
        StyleId::TextColor,
        StyleId::TextAlign,
        StyleId::LineHeight,
    ] {
        for parent in 0..4 {
            for child in 0..4 {
                for kind in [0, 5, 8] {
                    let style = |mask: u32| {
                        let mut s = StyleProps::default();
                        if mask & 1 != 0 {
                            s.mask.set(id)
                        }
                        if mask & 2 != 0 {
                            s.written.set(id)
                        }
                        s
                    };
                    let mut t = StyleTree::new();
                    t.set_root_font_size(18.).unwrap();
                    t.apply(&[
                        operation(0, 1, 0, &[]),
                        operation(0, 2, kind, &[]),
                        prop(2, PropId::Type, "button"),
                        patch(1, style(parent)),
                        patch(2, style(child)),
                        operation(3, 1, 0, &[2]),
                        operation(4, 1, 0, &[]),
                    ])
                    .unwrap();
                    let n = t.node(2).unwrap();
                    let p = t.node(1).unwrap();
                    let flags = |node: exact_kernel_style::style_tree::StyleNodeRef| {
                        u32::from(node.style.mask.has(id))
                            | u32::from(node.style.written.has(id)) << 1
                            | u32::from(node.starts(id)) << 2
                    };
                    let resolved = n.computed_row(id, |s| {
                        if std::ptr::eq(s, n.style) {
                            1
                        } else if std::ptr::eq(s, p.style) {
                            2
                        } else if id == StyleId::FontSize {
                            6
                        } else {
                            3
                        }
                    });
                    let mut v = Vec::new();
                    words(
                        &mut v,
                        &[
                            id.inherited() as u32,
                            u32::from(id == StyleId::FontSize),
                            flags(n),
                            flags(p),
                            n.source_of(id).unwrap_or_default(),
                            resolved,
                            n.says(id) as u32,
                        ],
                    );
                    emit(4, v);
                }
            }
        }
    }
    for shorthand in [false, true] {
        let mut t = StyleTree::new();
        let mut s = StyleProps::default();
        let id = style::relative::text_style("-exact-body").unwrap();
        s.mask.set(StyleId::FontSize);
        s.relative.put(
            StyleId::FontSize,
            Some((style::relative::Unit::TextStyle(id), 1.)),
        );
        t.apply(&[
            operation(0, 1, 0, &[]),
            operation(0, 2, 1, &[]),
            prop(1, PropId::FontShorthand, shorthand),
            patch(1, s),
            operation(3, 1, 0, &[2]),
            operation(4, 1, 0, &[]),
        ])
        .unwrap();
        let n = t.node(2).unwrap();
        let computed = n.computed_row(StyleId::FontWeight, |s| s.mask.has(StyleId::FontWeight));
        assert!(computed);
        let mut v = Vec::new();
        words(
            &mut v,
            &[
                shorthand as u32,
                t.node(1).unwrap().starts(StyleId::FontWeight) as u32,
                computed as u32,
            ],
        );
        emit(8, v)
    }
}
fn masks() {
    let mut seed = 2039001;
    for i in 0..35 {
        let mut own = StyleMask::EMPTY;
        let mut want = StyleMask::ALL;
        if i == 1 {
            own = want
        }
        if i == 2 {
            want = own
        }
        if i >= 3 {
            for w in own.words.iter_mut().chain(want.words.iter_mut()) {
                *w = (next(&mut seed) as u64) << 32 | next(&mut seed) as u64
            }
        }
        let mut v = Vec::new();
        for w in want
            .words
            .into_iter()
            .chain(StyleMask::INHERITED.words)
            .chain(own.words)
        {
            v.extend(w.to_le_bytes())
        }
        let ids: Vec<_> = StyleMask::INHERITED
            .iter()
            .filter(|&id| want.has(id) && !own.has(id))
            .map(|id| id.bit() as u8)
            .collect();
        bytes(&mut v, &ids);
        emit(5, v)
    }
    let mut t = StyleTree::new();
    let mut s = StyleProps::default();
    s.set_dynamic(StyleId::TextColor, &StyleValue::Text("#112233".into()))
        .unwrap();
    t.apply(&[
        operation(0, 1, 0, &[]),
        operation(0, 2, 1, &[]),
        patch(1, s),
        operation(3, 1, 0, &[2]),
    ])
    .unwrap();
    let n = t.node(2).unwrap();
    let row = n.computed_style(StyleMask::ALL);
    assert_eq!(row.text_color, n.text_color());
    assert!(row.mask.has(StyleId::TextColor));
}
fn choices() {
    for requested in [None, Some(""), Some("x"), Some("a b"), Some("absent")] {
        for disabled in 0..8 {
            let mut t = StyleTree::new();
            t.apply(&[
                operation(0, 0, 8, &[]),
                prop(0, PropId::Type, "select"),
                operation(0, 7, 0, &[]),
                operation(3, 0, 0, &[1, 2, 3, 7, 8]),
            ])
            .unwrap();
            if let Some(s) = requested {
                t.apply(&[prop(0, PropId::Value, s)]).unwrap()
            }
            for i in 1..=3 {
                t.apply(&[
                    operation(0, i, 1, &[]),
                    prop(i, PropId::SemanticTag, "option"),
                    prop(i, PropId::Text, " a\n b "),
                    prop(i, PropId::Disabled, (disabled & (1 << (i - 1))) != 0),
                ])
                .unwrap();
                if i != 1 {
                    t.apply(&[prop(i, PropId::Value, "x")]).unwrap()
                }
            }
            let choices = t.select_choices(0);
            assert_eq!(choices.len(), 3);
            let flags: Vec<_> = choices
                .iter()
                .map(|c| u8::from(requested == Some(c.value.as_str())) | u8::from(c.disabled) << 1)
                .collect();
            let mut v = Vec::new();
            words(&mut v, &[t.select_chosen(0).unwrap().view]);
            bytes(&mut v, &flags);
            emit(6, v);
        }
    }
    let mut t = StyleTree::new();
    t.apply(&[operation(0, 1, 0, &[])]).unwrap();
    assert!(t.select_chosen(1).is_none());
    emit(6, vec![0; 8]);
    for s in [None, Some(""), Some("a"), Some("a\0"), Some("树")] {
        for key in ["", "a", "a\0", "b", "a\n", "树"] {
            let mut t = StyleTree::new();
            t.apply(&[
                operation(0, 0, 0, &[]),
                operation(0, 1, 1, &[]),
                operation(3, 0, 0, &[1, 1]),
                operation(4, 0, 0, &[]),
            ])
            .unwrap();
            if let Some(text) = s {
                t.apply(&[prop(1, PropId::Id, text), prop(1, PropId::TestId, text)])
                    .unwrap()
            }
            let ids = t.find_by_test_id(key);
            assert_eq!(ids, t.find_by_id(key));
            assert_eq!(ids.first().copied(), t.find_first_by_test_id(key));
            let mut v = Vec::new();
            words(&mut v, &[s.is_some() as u32, (!ids.is_empty()) as u32]);
            bytes(&mut v, s.unwrap_or("").as_bytes());
            bytes(&mut v, key.as_bytes());
            emit(7, v)
        }
    }
}
fn relative() {
    let mut t = StyleTree::default();
    let mut a = StyleProps::default();
    let mut b = StyleProps::default();
    a.set_dynamic(StyleId::FontSize, &StyleValue::Text("1.5rem".into()))
        .unwrap();
    b.set_dynamic(StyleId::PaddingTop, &StyleValue::Text("2em".into()))
        .unwrap();
    b.set_dynamic(StyleId::FontSize, &StyleValue::Text("0.5em".into()))
        .unwrap();
    t.apply(&[
        operation(0, 1, 0, &[]),
        operation(0, 2, 1, &[]),
        patch(1, a),
        patch(2, b),
        operation(3, 1, 0, &[2]),
        operation(4, 1, 0, &[]),
    ])
    .unwrap();
    let child = t.node(2).unwrap();
    assert_eq!(child.style.font_size, 12.);
    assert_eq!(child.style.padding_top, Dimension::Points(24.));
    let ids: Vec<_> = child.style.relative.iter().map(|r| r.0.bit()).collect();
    let mut v = Vec::new();
    list(&mut v, &ids);
    let mut order: Vec<_> = (0..ids.len() as u32).collect();
    order.sort_by_key(|&i| ids[i as usize] != StyleId::FontSize.bit());
    list(&mut v, &order);
    emit(9, v)
}
fn missing_child() {
    if std::env::args().nth(1).as_deref() == Some("missing") {
        let mut t = StyleTree::new();
        t.apply(&[
            operation(0, 1, 0, &[]),
            operation(3, 1, 0, &[9]),
            operation(4, 1, 0, &[]),
        ])
        .unwrap();
        let node = t.node(1).unwrap();
        assert_eq!(t.preorder_nodes().len(), 1);
        let mut iter = node.child_nodes();
        assert_eq!(iter.len(), 1);
        std::panic::set_hook(Box::new(|e| {
            eprint!("{}", e.payload_as_str().unwrap());
            std::process::exit(77);
        }));
        let _ = iter.next_back();
        std::process::exit(0);
    }
    let sample = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("missing")
        .output()
        .unwrap();
    assert_eq!(sample.status.code(), Some(77));
    assert_eq!(sample.stderr, b"child node exists");
    emit(10, sample.stderr);
}
fn partial_commit() {
    let mut t = StyleTree::new();
    let mut a = StyleProps::default();
    a.set_dynamic(StyleId::FontSize, &StyleValue::Text("1.5rem".into()))
        .unwrap();
    t.set_root_font_size(32.).unwrap();
    let before = a.font_size;
    let err = t
        .apply(&[
            operation(0, 1, 0, &[]),
            patch(1, a),
            operation(4, 1, 0, &[]),
            operation(4, 19, 0, &[]),
            operation(0, 19, 0, &[]),
        ])
        .unwrap_err();
    assert_eq!(err, "unknown root style node 19");
    assert!(t.node(19).is_none());
    assert_eq!(t.node(1).unwrap().style.font_size, before);
    let copy = t.clone();
    t.apply(&[]).unwrap();
    assert_eq!(t.node(1).unwrap().style.font_size, 48.);
    assert_eq!(copy.node(1).unwrap().style.font_size, before);
}
fn main() {
    missing_child();
    partial_commit();
    graph();
    settings();
    cascade();
    masks();
    choices();
    relative();
    starts();
    initial_examples();
    query_examples();
    document_examples();
    page_examples();
    retained_examples();
    prop_examples();
    measure_examples();
}

fn starts() {
    use style::metrics::{set_column, Column};
    for column in [Column::Web, Column::Neutral] {
        set_column(column);
        for (kind, appearance, ty, role, tag, navigation, children) in [
            (5, Appearance::Auto, "", "", "", false, &[][..]),
            (5, Appearance::None, "", "", "", false, &[]),
            (5, Appearance::Textfield, "", "", "", false, &[]),
            (8, Appearance::Auto, "button", "", "", false, &[]),
            (8, Appearance::Auto, "button", "tab", "", false, &[]),
            (8, Appearance::Auto, "button", "menuitem", "", false, &[]),
            (
                8,
                Appearance::Auto,
                "button",
                "menuitemcheckbox",
                "",
                false,
                &[],
            ),
            (
                8,
                Appearance::Auto,
                "button",
                "menuitemradio",
                "",
                false,
                &[],
            ),
            (
                8,
                Appearance::Auto,
                "button",
                "menuitemradio ",
                "",
                false,
                &[],
            ),
            (8, Appearance::Auto, "button", "Tab", "", false, &[]),
            (0, Appearance::Auto, "", "", "header", false, &[]),
            (0, Appearance::Auto, "", "", "header", true, &[]),
            (0, Appearance::Auto, "", "", "Header", true, &[]),
            (0, Appearance::Auto, "", "tablist", "", false, &[0, 1, 3]),
            (0, Appearance::Auto, "", "tablist", "", false, &[3, 4, 0]),
            (0, Appearance::Auto, "", "tablist", "", false, &[4, 4]),
            (0, Appearance::Auto, "", "radiogroup", "", false, &[]),
            (0, Appearance::Auto, "", "radiogroup", "", false, &[0, 2]),
            (0, Appearance::Auto, "", "radiogroup", "", false, &[2, 1, 2]),
            (0, Appearance::Auto, "", "radiogroup", "", false, &[2, 0]),
            (0, Appearance::Auto, "", "radiogroup", "", false, &[2, 2]),
            (
                8,
                Appearance::Auto,
                "button",
                "radiogroup",
                "header",
                true,
                &[2, 2],
            ),
            (5, Appearance::Auto, "", "tablist", "header", true, &[4]),
        ] {
            let mut t = StyleTree::new();
            let mut s = StyleProps::default();
            s.appearance = appearance;
            s.mask.set(StyleId::Appearance);
            let mut ops = vec![
                operation(0, 1, 0, &[]),
                operation(0, 2, kind, &[]),
                prop(2, PropId::Type, ty),
                prop(2, PropId::AccessibilityRole, role),
                prop(2, PropId::SemanticTag, tag),
                patch(2, s),
                operation(3, 1, 0, &[2]),
            ];
            if navigation {
                ops.push(prop(1, PropId::NavigationKey, "nav"))
            }
            let mut ids = vec![];
            for (i, &code) in children.iter().enumerate() {
                let id = 3 + i as u32;
                ids.push(id);
                if code == 0 {
                    continue;
                }
                ops.push(operation(0, id, if code == 2 { 8 } else { 0 }, &[]));
                if code == 2 {
                    ops.push(prop(id, PropId::Type, "radio"))
                }
                if code >= 3 {
                    ops.push(prop(id, PropId::AccessibilityRole, "tab"))
                }
                if code == 4 {
                    ops.push(prop(id, PropId::AccessibilityControls, "target"))
                }
            }
            ops.push(operation(3, 2, 0, &ids));
            t.apply(&ops).unwrap();
            let n = t.node(2).unwrap();
            let mut v = vec![];
            words(
                &mut v,
                &[
                    column as u32,
                    kind,
                    n.style.appearance as u32,
                    control::control_kind(n.node_type, n.props).map_or(u32::MAX, |c| c as u32),
                    navigation as u32,
                ],
            );
            bytes(&mut v, tag.as_bytes());
            bytes(&mut v, role.as_bytes());
            bytes(&mut v, children);
            let mask = [
                StyleId::BorderWidthBottom,
                StyleId::BorderWidthTop,
                StyleId::BorderRadiusTopLeft,
                StyleId::TextAlign,
                StyleId::WhiteSpace,
                StyleId::TextTransform,
                StyleId::LineHeight,
            ]
            .into_iter()
            .enumerate()
            .fold(0, |bits, (i, id)| bits | (u32::from(n.starts(id)) << i));
            words(&mut v, &[mask]);
            emit(11, v);
        }
    }
    set_column(Column::Web);
    for flags in 0..4 {
        let mut t = StyleTree::new();
        let mut env = Env::new(-0., 2., 3., 4.);
        if flags & 1 != 0 {
            env.root_local = Some([5., 6., 7., 8.])
        }
        if flags & 2 != 0 {
            env.local = Some([9., 10., 11., 12.])
        }
        t.set_env(env);
        let mut v = vec![];
        words(&mut v, &[flags]);
        words(
            &mut v,
            &t.env_with_root_insets().local.unwrap().map(f32::to_bits),
        );
        emit(12, v);
    }
}

fn initial_rows(slot: u32, s: &StyleProps, weight: u16, leading: LineHeight) {
    let mut v = vec![];
    let (present, n) = match leading {
        LineHeight::Number(n) => (1, n.to_bits()),
        LineHeight::Normal => (0, 0),
        _ => unreachable!(),
    };
    let ids = s.mask.iter().collect::<Vec<_>>();
    assert_eq!(s.written, StyleMask::EMPTY);
    assert!(s.relative.is_empty());
    words(
        &mut v,
        &[slot, u32::from(weight), present, n, ids.len() as u32],
    );
    for id in ids {
        let (tag, bits) = match id {
            StyleId::TextIndent
            | StyleId::TextShadow
            | StyleId::TextTransform
            | StyleId::FontVariantLigatures
            | StyleId::FontVariantNumeric => (1, 0),
            StyleId::TextAlign if s.text_align == TextAlign::Start => (1, 0),
            StyleId::TextAlign => (5, s.text_align as u32),
            StyleId::WhiteSpace => (5, s.white_space as u32),
            StyleId::PositionType => (5, s.position_type as u32),
            StyleId::BorderStyleTop => (5, s.border_style_top as u32),
            StyleId::BorderStyleBottom => (5, s.border_style_bottom as u32),
            StyleId::FontWeight => (6, s.font_weight as u32),
            _ => match s.get(id) {
                RowValue::ColorValue(ColorValue::Role(i)) => (2, u32::from(i)),
                RowValue::Dimension(Dimension::Points(n)) => (3, n.to_bits()),
                RowValue::Number(n) => (4, (n as f32).to_bits()),
                RowValue::LineHeight(LineHeight::Normal) => (7, 0),
                RowValue::LineHeight(LineHeight::Number(n)) => (8, n.to_bits()),
                _ => panic!("unexpected start {slot} {id:?}"),
            },
        };
        words(&mut v, &[id.bit(), tag, bits]);
    }
    emit(13, v);
}

fn initial_examples() {
    use style::metrics::{set_column, Column};
    for slot in [1, 2, 3, 5, 6, 7, 8, 9, 10] {
        set_column(if matches!(slot, 5..=7) {
            Column::Web
        } else {
            Column::Neutral
        });
        let mut t = StyleTree::new();
        let mut ops = vec![
            operation(0, 1, 0, &[]),
            operation(
                0,
                2,
                match slot {
                    1..=3 => 0,
                    5 | 8 => 5,
                    _ => 8,
                },
                &[],
            ),
            operation(3, 1, 0, &[2]),
        ];
        let row = match slot {
            1 => {
                ops.push(prop(1, PropId::NavigationKey, "key"));
                ops.push(prop(2, PropId::SemanticTag, "header"));
                StyleId::BorderWidthBottom
            }
            2 => {
                ops.push(prop(2, PropId::AccessibilityRole, "tablist"));
                ops.push(operation(0, 3, 0, &[]));
                ops.push(prop(3, PropId::AccessibilityRole, "tab"));
                ops.push(prop(3, PropId::AccessibilityControls, "id"));
                ops.push(operation(3, 2, 0, &[3]));
                StyleId::BorderWidthTop
            }
            3 => {
                ops.push(prop(2, PropId::AccessibilityRole, "radiogroup"));
                ops.push(operation(0, 3, 8, &[]));
                ops.push(prop(3, PropId::Type, "radio"));
                ops.push(operation(3, 2, 0, &[3]));
                StyleId::BorderRadiusTopLeft
            }
            _ => {
                ops.push(prop(2, PropId::Type, "button"));
                if slot == 7 || slot == 10 {
                    ops.push(prop(2, PropId::AccessibilityRole, "tab"))
                }
                StyleId::TextAlign
            }
        };
        t.apply(&ops).unwrap();
        let node = t.node(2).unwrap();
        assert!(node.starts(row));
        node.computed_row(row, |s| initial_rows(slot, s, 0, LineHeight::Normal));
    }
    for col in [
        Column::Web,
        Column::Mac,
        Column::Neutral,
        Column::Material,
        Column::Terminal,
        Column::Ios,
    ] {
        set_column(col);
        for (i, spec) in TEXT_STYLES.iter().enumerate() {
            let mut t = StyleTree::new();
            let mut s = StyleProps::default();
            s.mask.set(StyleId::FontSize);
            s.relative.put(
                StyleId::FontSize,
                Some((style::relative::Unit::TextStyle(i as u8), 1.)),
            );
            t.apply(&[
                operation(0, 1, 1, &[]),
                prop(1, PropId::FontShorthand, true),
                patch(1, s),
            ])
            .unwrap();
            for root in [17., 23., 28.] {
                t.set_root_font_size(root).unwrap();
                let node = t.node(1).unwrap();
                let weight = spec.weights[style::relative::column_index(col)];
                let leading = style::relative::text_style_leading(i as u8, col, root);
                node.computed_row(StyleId::FontWeight, |s| initial_rows(4, s, weight, leading));
            }
        }
    }
    set_column(Column::Web);
}

fn query_examples() {
    for children in [
        &[][..],
        &[0][..],
        &[u32::MAX, 0, 0, 3, 1],
        &[1, 0, 3, u32::MAX],
    ] {
        let mut t = StyleTree::new();
        t.apply(&[
            operation(0, 2, 0, &[]),
            operation(0, 0, 0, &[]),
            operation(0, u32::MAX, 0, &[]),
            operation(0, 1, 0, &[]),
            operation(0, 3, 0, &[]),
            operation(3, 2, 0, children),
        ])
        .unwrap();
        let node = t.node(2).unwrap();
        for turns in 0..(1 << children.len()) {
            let mut it = node.child_nodes();
            let mut raw = vec![];
            list(&mut raw, children);
            words(&mut raw, &[turns]);
            for i in 0..children.len() {
                let n = if turns & (1 << i) != 0 {
                    it.next_back()
                } else {
                    it.next()
                }
                .unwrap();
                words(&mut raw, &[n.id, it.len() as u32]);
            }
            assert!(it.next().is_none() && it.next_back().is_none());
            emit(14, raw);
        }
    }
    for scheme in ColorScheme::ALL {
        let mut s = StyleProps::default();
        s.color_scheme = scheme;
        s.mask.set(StyleId::ColorScheme);
        let mut t = StyleTree::new();
        t.apply(&[
            operation(0, 1, 0, &[]),
            operation(0, 2, 1, &[]),
            patch(1, s),
            operation(3, 1, 0, &[2]),
        ])
        .unwrap();
        let n = t.node(2).unwrap();
        let mut v = vec![];
        words(
            &mut v,
            &[
                scheme as u32,
                n.color_scheme_dark().map_or(0, |b| 1 + 2 * u32::from(b)),
            ],
        );
        emit(15, v);
    }
    for parent in [false, true] {
        for font in [false, true] {
            for own in [false, true] {
                if font && !own {
                    continue;
                }
                let mut t = StyleTree::new();
                t.set_root_font_size(23.).unwrap();
                let mut p = StyleProps::default();
                p.set_dynamic(StyleId::FontSize, &StyleValue::Number(37.))
                    .unwrap();
                let mut s = StyleProps::default();
                if own && !font {
                    s.set_dynamic(StyleId::FontSize, &StyleValue::Number(41.))
                        .unwrap();
                }
                let id = if font {
                    StyleId::FontSize
                } else {
                    StyleId::PaddingTop
                };
                s.set_dynamic(id, &StyleValue::Text("1em".into())).unwrap();
                t.apply(&[
                    operation(0, 1, 0, &[]),
                    operation(0, 2, 0, &[]),
                    patch(1, p),
                    patch(2, s),
                    operation(3, 1, 0, if parent { &[2] } else { &[] }),
                    operation(4, if parent { 1 } else { 2 }, 0, &[]),
                ])
                .unwrap();
                let n = t.node(2).unwrap();
                let answer = if font {
                    n.style.font_size
                } else if let Dimension::Points(px) = n.style.padding_top {
                    px
                } else {
                    unreachable!()
                };
                let mut v = vec![];
                words(
                    &mut v,
                    &[
                        font as u32,
                        parent as u32,
                        own as u32,
                        23f32.to_bits(),
                        37f32.to_bits(),
                        n.computed_row(StyleId::FontSize, |s| s.font_size.to_bits()),
                        n.style.font_size.to_bits(),
                        answer.to_bits(),
                    ],
                );
                emit(16, v)
            }
        }
    }
}

fn document_examples() {
    let mut t = StyleTree::new();
    let mut s = StyleProps::default();
    s.set_dynamic(
        StyleId::PaddingTop,
        &StyleValue::Text("-exact-hairline".into()),
    )
    .unwrap();
    t.apply(&[
        operation(0, 1, 0, &[]),
        patch(1, s),
        operation(4, 1, 0, &[]),
    ])
    .unwrap();
    let mut v = vec![];
    for (root, x) in [
        (true, 16.),
        (false, 1.),
        (true, 26.),
        (false, 2.),
        (false, -1.),
        (true, 0.),
        (true, 16.),
        (false, 3.),
        (true, f32::NAN),
        (false, f32::INFINITY),
    ] {
        let result = if root {
            t.set_root_font_size(x)
        } else {
            t.set_display_scale(x)
        };
        let n = t.node(1).unwrap();
        let (font, mask) = n.computed_row(StyleId::FontSize, |s| {
            (s.font_size, s.mask.has(StyleId::FontSize))
        });
        let Dimension::Points(device) = n.style.padding_top else {
            unreachable!()
        };
        words(
            &mut v,
            &[
                root as u32,
                x.to_bits(),
                result.is_ok() as u32,
                font.to_bits(),
                mask as u32,
                device.to_bits(),
            ],
        );
    }
    emit(17, v);
    for set in [false, true] {
        let mut t = StyleTree::new();
        let mut s = StyleProps::default();
        if set {
            s.set_dynamic(StyleId::TextColor, &StyleValue::Text("#abcd12".into()))
                .unwrap();
        }
        t.apply(&[
            operation(0, 1, 0, &[]),
            operation(0, 2, 1, &[]),
            patch(1, s),
            operation(3, 1, 0, &[2]),
        ])
        .unwrap();
        let node = t.node(2).unwrap();
        let mut v = vec![];
        let id = StyleId::TextColor;
        words(&mut v, &[id.bit()]);
        let source = node.computed_row(id, |s| s.mask);
        let result = node.computed_style(StyleMask::of(id)).mask;
        for n in source.words.into_iter().chain(result.words) {
            v.extend(n.to_le_bytes())
        }
        emit(18, v);
    }
}

fn page_examples() {
    let mut v = vec![];
    let font = ControlFont {
        family: "Body 文字".into(),
        family_id: 5,
        size: 11.,
        weight: 550,
        style: FontStyle::Normal,
    };
    let rect = Rect::new(0., 2., 3., 4.);
    let mut tree = StyleTree::new();
    tree.set_root_font_size(19.).unwrap();
    for flags in 0..1024 {
        let mut page = Env::new(-0., 2., -3., 4.);
        page.cols = 2;
        page.rows = 3;
        page.segments = vec![rect];
        page.viewport_width = 350.;
        page.viewport_height = 850.;
        page.root_font_size = 27.;
        page.cell_borders = flags & 1 != 0;
        page.cell_spaces = flags & 2 != 0;
        page.border_scale = (flags & 4 != 0).then_some(1.5);
        page.control_text_styles = (flags & 8 != 0).then(|| ControlTextStyles {
            field: font.clone(),
            textarea: font.clone(),
            button: font.clone(),
        });
        page.button_fonts = (flags & 16 != 0).then(|| ButtonFonts {
            small: Some(font.clone()),
            ..Default::default()
        });
        page.screen = (flags & 32 != 0).then_some((490., 870.));
        page.regions = (flags & 64 != 0).then_some([[1., 3., 4., 2.]; 5]);
        page.titlebar_area = (flags & 128 != 0).then_some(rect);
        page.root_local = (flags & 256 != 0).then_some([9., 8., 7., 6.]);
        page.local = (flags & 512 != 0).then_some([1., 2., 3., 4.]);
        tree.set_env(page.clone());
        let e = tree.env();
        assert_eq!(e, page);
        if flags == 0 {
            words(
                &mut v,
                &[
                    e.top.to_bits(),
                    e.right.to_bits(),
                    e.bottom.to_bits(),
                    e.left.to_bits(),
                    u32::from(e.cols) | u32::from(e.rows) << 8,
                    e.viewport_width.to_bits(),
                    e.viewport_height.to_bits(),
                    e.root_font_size.to_bits(),
                ],
            );
        }
        let present = [
            e.cell_borders,
            e.cell_spaces,
            e.border_scale.is_some(),
            e.control_text_styles.is_some(),
            e.button_fonts.is_some(),
            e.screen.is_some(),
            e.regions.is_some(),
            e.titlebar_area.is_some(),
            e.root_local.is_some(),
            e.local.is_some(),
        ];
        let mut mask = 0;
        for (i, active) in present.iter().enumerate() {
            if *active {
                mask |= 1u32 << i;
            }
        }
        words(&mut v, &[mask]);
        let frozen = tree.clone();
        assert!(!tree
            .set_segments(2, 3, vec![Rect::new(-0., 2., 3., 4.)])
            .unwrap());
        assert_eq!(tree.env().segments[0].x.to_bits(), (-0.0f32).to_bits());
        assert!(tree.set_segments(0, 255, vec![]).unwrap());
        let after = tree.env();
        assert_eq!((after.cols, after.rows, after.segments.len()), (0, 255, 0));
        assert_eq!(frozen.env(), page);
        assert_eq!(frozen.env().segments[0].x.to_bits(), 0);
    }
    emit(19, v);
}

fn retained_examples() {
    use style::metrics::{set_column, Column};
    use ColorValue::*;
    fn fields(v: ColorValue) -> [u32; 5] {
        match v {
            Fixed(Color(x)) => [0, x, 0, 0, 0],
            LightDark(Color(x), Color(y)) => [1, x, y, 0, 0],
            Role(n) => [2, n.into(), 0, 0, 0],
            Platform(n) => [3, n.into(), 0, 0, 0],
            Wide(n) => [4, n.into(), 0, 0, 0],
            Moving([x, y, z], a) => [5, x as u16 as u32, y as u16 as u32, z as u16 as u32, a.into()],
            Profiled(n) => [6, n.into(), 0, 0, 0],
        }
    }
    let id = StyleId::TextColor;
    for color in [
        Fixed(Color(0x112233ff)),
        LightDark(Color(0), Color(0xffffffff)),
        Role(17),
        Platform(65535),
        Wide(0),
        Moving([i16::MIN, -1, i16::MAX], 241),
        Profiled(1),
    ] {
        let mut t = StyleTree::new();
        let mut s = StyleProps::default();
        s.text_color = color;
        s.mask.set(id);
        s.written.set(id);
        t.apply(&[
            operation(0, 0, 0, &[]),
            operation(0, 1, 0, &[]),
            operation(0, 2, 5, &[]),
            operation(3, 0, 0, &[1]),
            operation(3, 1, 0, &[2]),
            operation(4, 0, 0, &[]),
            patch(0, s),
        ]).unwrap();
        let saved = t.clone();
        for step in 0..6 {
            set_column(if step == 0 { Column::Web } else { Column::Neutral });
            match step {
                2 => t.apply(&[prop(2, PropId::SemanticTag, "header")]).unwrap(),
                3 => t.apply(&[prop(1, PropId::NavigationKey, "")]).unwrap(),
                4 => t.apply(&[operation(0, 2, 1, &[])]).unwrap(),
                5 => t = saved.clone(),
                _ => {}
            }
            let n = t.node(2).unwrap();
            let mut v = vec![];
            words(&mut v, &[step]);
            words(&mut v, &fields(color));
            words(&mut v, &[n.source_of(id).unwrap_or(99), n.starts(id) as u32, n.says(id) as u32]);
            words(&mut v, &fields(n.text_color()));
            emit(20,v);
        }
    }
    set_column(Column::Web);
}

fn prop_examples() {
    fn raw(value: &PropValue) -> (u32, u64) {
        match value {
            PropValue::Str(s) => (0, s.len() as u64),
            PropValue::Bool(b) => (1, *b as u64),
            PropValue::Int(i) => (2, *i as u64),
            PropValue::Float(f) => (3, f.to_bits()),
        }
    }
    let mut tree = StyleTree::new();
    tree.apply(&[operation(0, 0, 0, &[])]).unwrap();
    let mut v = Vec::new();
    for (i, value) in [
        (7, PropValue::Int(i64::MIN)), (1, PropValue::Bool(true)),
        (4, PropValue::Float(-0.0)), (7, "東京".into()),
        (0, PropValue::Float(f64::MAX)), (4, PropValue::Int(-1)),
        (7, PropValue::Bool(false)), (1, "".into()),
    ] {
        let prop = PropId::ALL[i];
        let (tag, bits) = raw(&value);
        tree.apply(&[StyleOp::SetProp { id: 0, prop, value: value.clone() }]).unwrap();
        let props = tree.node(0).unwrap().props;
        assert_eq!(props.get(prop), Some(&value));
        words(&mut v, &[prop as u32, tag]);
        v.extend(bits.to_le_bytes());
        words(&mut v, &[props.iter().count() as u32]);
        for (key, stored) in props.iter() {
            let (tag, bits) = raw(stored);
            words(&mut v, &[key as u32, tag]);
            v.extend(bits.to_le_bytes());
        }
    }
    emit(21, v);
}

fn measure_examples() {
    use style::{metrics::Column, relative::{self, Unit}};
    let mut v = Vec::new();
    let mut env = Env::default();
    env.viewport_width = 350.;
    for unit in [Unit::Rem, Unit::Viewport(ViewportUnit::Vw), Unit::Em,
        Unit::TextStyle(0), Unit::Hairline, Unit::Ramp(0), Unit::TextStyleAtMost(0)] {
        v.extend(unit.px(1.25, 23., 7., relative::device_pixel(2.), &env).to_bits().to_le_bytes());
    }
    for column in [Column::Web, Column::Ios, Column::Mac, Column::Neutral] {
        let i = relative::text_style("-exact-body").unwrap();
        let weight = TEXT_STYLES[i as usize].weights[relative::column_index(column)];
        let (tag, bits) = match relative::text_style_leading(i, column, 23.) {
            LineHeight::Normal => (0, 0),
            LineHeight::Number(x) => (1, x.to_bits()),
            _ => unreachable!(),
        };
        words(&mut v, &[i.into(), weight.into(), tag, bits]);
    }
    emit(22, v);
}
