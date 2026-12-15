// Differential with the original crate. Both implementations receive the
// same decoded plan, external callbacks, layout geometry and query words.
use crate::display_bridge::Query;
use exact_core::{
    layout_seam::eligibility::BoxStyle,
    style_ir::{StylePropId as Prop, StyleValue as Val},
};

fn links() -> crate::Links {
    crate::Links {
        product: None,
        clipboard: None,
        style_column: None,
        property_mask: crate::VIEWPORT_MINIMA,
        body: |_| unreachable!(),
        opcodes: |_| false,
        layout: None,
        run: None,
        styles: None,
        routes: None,
        regions: None,
        clips: None,
        data: None,
        fetches: None,
        theme: None,
        columns: None,
        native: None,
    }
}

fn positioned(p: &Plan, boxes: &[BoxStyle]) -> (usize, Vec<&'static str>) {
    let children = vec![1; boxes.len()];
    let mut expected = Vec::new();
    let mut got = Vec::new();
    let n = style::positioned_gaps::<{ u32::MAX }>(
        p,
        links(),
        boxes,
        &children,
        |i| i.checked_sub(1),
        |k| expected.push(k),
    );
    let m = k_style::positioned_gaps::<{ u32::MAX }>(
        p,
        links(),
        boxes,
        &children,
        |i| i.checked_sub(1),
        |k| got.push(k),
    );
    assert_eq!(
        (n, &expected),
        (m, &got),
        "box count {} strings {:?}",
        boxes.len(),
        p.strings
    );
    (m, got)
}

fn depth() -> bool {
    for d in [127usize, 128, 129] {
        let mut p = Plan::default();
        let mut boxes = Vec::new();
        for i in 0..=d {
            node(&mut p, 0, i.checked_sub(1).map(|j| j as u32), 0, 0);
            boxes.push(BoxStyle::default());
        }
        boxes[d].apply(Prop::POSITION, Val::Keyword(1));
        if positioned(&p, &boxes).1.len() != usize::from(d > 128) {
            return false;
        }
    }
    seen(56)
}

fn text_input(i: u32, seed: &mut u32) -> String {
    const WORDS: &[&str] = &[
        "",
        "none",
        "text",
        "all",
        "auto",
        "TEXT",
        "block",
        "0px",
        "static",
        "100%",
        "layout.positioned-paint-order",
        "layout.image-paint-order",
        "node.Canvas",
        "style.z_index",
        "style.opacity",
        "style.translate",
        "style.scale",
        "prop.backgroundMaterial",
        "prop.buttonStyle",
        "layout.computed-offset-basis",
        "1fr",
        "repeat(2,1fr)",
        "relative",
        "dialog",
        "(",
        ")",
        "\0",
        "Ω",
        "🦀",
    ];
    const SEP: &[&str] = &[
        "\n", "\r\n", " ", "\u{a0}", "\u{2028}", "\u{200b}", "\u{feff}", "\0", "(", ")", "-", "🦀",
    ];
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    let n = *seed as usize;
    let w = WORDS[(i as usize / 10) % WORDS.len()];
    let sep = SEP[(n >> 16) % SEP.len()];
    match i % 10 {
        0 | 1 => w.into(),
        2 => format!("{w}{sep}"),
        3 => format!("{sep}{w}"),
        4 => format!("{w}{sep}{}", WORDS[n % WORDS.len()]),
        5 => format!("repeat({},minmax({w},{sep}1fr))", n % 32),
        6 => format!("{}.{:02}%", n % 101, n % 100),
        7 => format!(
            "{w}{}{}",
            char::from_u32((n % 0x110000) as u32).unwrap_or('�'),
            n
        ),
        8 => format!("{}{w}", (i & 255) as u8 as char),
        _ if i % 10000 == 9 => "Ω".repeat(2048),
        _ => format!("{}({w}{sep})", n),
    }
}

fn invalid(i: u32, word: &str) {
    // Rust cannot construct an invalid &str. Check the projection rejects it
    // before any operation can observe a partial string.
    let mut q = Query::default();
    q.push(word);
    q.text.extend_from_slice(
        [
            &[0xff][..],
            &[0x80],
            &[0xc0, 0x80],
            &[0xed, 0xa0, 0x80],
            &[0xf0, 0x90],
        ][(i % 5) as usize],
    );
    assert!(std::str::from_utf8(&q.text).is_err());
    let n = q.text.len() as u32;
    let mut work = [0; 8];
    let mut dst = [0; 128];
    for (op, row) in [
        (23, vec![0, 0, 0, 0, 1, 174, 0, n]),
        (35, vec![n]),
        (36, vec![n]),
        (39, vec![1, 0, n]),
        (59, vec![0, 1, 1, 0, n]),
        (43, vec![n, 7, n]),
        (51, vec![0, 0, 0, 0, 1, 1, 24, 1, 1, 0, 0, n, 1]),
        (
            46,
            vec![
                0,
                0,
                0,
                1,
                u32::MAX,
                0,
                1,
                0,
                1,
                23,
                0,
                0,
                0,
                0,
                n,
                0,
                0,
                0,
                0,
                0,
                1,
            ],
        ),
        (
            56,
            vec![
                0,
                0,
                0,
                1,
                0,
                0,
                0,
                u32::MAX,
                0,
                0,
                0,
                0,
                1,
                0,
                0,
                1,
                1,
                31,
                6,
                1,
                0,
                0,
                n,
                0,
                0,
                0,
            ],
        ),
    ] {
        q.a = row;
        assert_eq!(
            q.run(op, &mut work, &mut dst),
            u32::MAX,
            "case {i} op {op} bytes {:?}",
            q.text
        );
    }
}

fn grammar() {
    let mut seed = 0x1258u32;
    let mut count = 0;
    let mut boxes = [BoxStyle::default(), BoxStyle::default()];
    boxes[0].apply(Prop::WIDTH, Val::Percent(10000));
    boxes[0].apply(Prop::HEIGHT, Val::Percent(10000));
    boxes[0].apply(Prop::MIN_WIDTH, Val::Length(0));
    boxes[1].apply(Prop::POSITION, Val::Keyword(2));
    assert!(boxes[0].viewport_with_zero_minima());
    let mut exemptions = 0;
    let mut valid_offsets = 0;
    for i in 0..1_000_000u32 {
        let word = text_input(i, &mut seed);
        let s = word.as_str();
        if i % 16 == 0 {
            invalid(i, s);
        }
        macro_rules! same {
            ($name:ident,$($arg:expr),*)=>{
                assert_eq!(style::$name($($arg),*),k_style::$name($($arg),*),
                    "{} case {i} word {s:?}",stringify!($name))
            }
        }
        let mut p = Plan::default();
        binding(&mut p, 174, s);
        binding(&mut p, 37, s);
        node(&mut p, (i % 3) as u8, None, 0, 1);
        same!(selection_boundary, &p, &p.node(NodesId(0)));
        let used = crate::Counts::from([(s.to_owned(), 1)]);
        same!(needs_paint_order, &used);
        same!(needs_offset_bases, &used);
        let mut b = p.binding(BindingsId(0));
        b.id = match i % 4 {
            0 => seed as u16,
            1 => 0,
            2 => u16::MAX,
            _ => (seed % 256) as u16,
        };
        if seed & 256 != 0 {
            b.kind = BindingKind::Prop;
        }
        same!(binding_name, &b);
        same!(ordinal, s, &[(0, ""), (1, "Ω"), (65535, "max")], b.id);
        let grid = p.binding(BindingsId(1));
        let needle = if seed & 512 == 0 { s } else { "1fr" };
        assert_eq!(
            style::grid_template_id::<false>(&p, &grid, needle),
            k_style::grid_template_id::<false>(&p, &grid, needle),
            "grid case {i} {s:?}"
        );

        let mut p = Plan::default();
        // A literal height is insufficient. The root needs a closed slot
        // whose possible values the original parser can prove exact.
        binding(&mut p, 1, "10px");
        p.strings.push("height");
        p.types.push(exact_plan::TypesRow {
            name: exact_plan::StrId(1),
            kind: exact_plan::TypeKind::String,
            elem: None,
            fields: Default::default(),
        });
        p.slots.push(exact_plan::SlotsRow {
            name: exact_plan::StrId(1),
            ty: exact_plan::TypesId(0),
            owner: None,
            init: p.binding(BindingsId(0)).expr,
            persist: false,
            late: false,
        });
        p.code
            .to_mut()
            .extend([Opcode::LoadSlot as u8, 0, 0, 0, 0, Opcode::Return as u8]);
        p.bindings.to_mut()[0].expr.offset = 6;
        binding(&mut p, 23, "relative");
        binding(&mut p, if seed & 1024 == 0 { 24 } else { 26 }, s);
        node(&mut p, 0, None, 0, 1);
        node(&mut p, 0, Some(0), 1, 2);
        let child = p.node(NodesId(1));
        let parse: crate::StyleLink =
            |_, _, v| crate::baked::scalar(Prop::HEIGHT, v, None).map(crate::Declaration::Set);
        let expected =
            (style::OFFSET_BASES.covers)(&mut Default::default(), &p, &child, parse, false);
        let got = (k_style::OFFSET_BASES.covers)(&mut Default::default(), &p, &child, parse, false);
        assert_eq!(expected, got, "offset case {i} {s:?}");
        valid_offsets += u32::from(got);

        let mut p = Plan::default();
        binding(&mut p, 23, s);
        node(&mut p, 0, None, 0, 1);
        // Give the block projection a proven local guard, isolating the
        // production flow_box check on the literal position declaration.
        let flow = style::audit_flow(&p, &p.node(NodesId(0)));
        let mut q = Query::from(vec![
            0,
            0,
            0,
            1,
            u32::MAX,
            0,
            1,
            0,
            1,
            23,
            0,
            0,
            0,
            0,
            s.len() as u32,
            0,
            0,
            0,
            0,
            0,
            1,
        ]);
        q.push(s);
        assert_eq!(
            q.words(46, 4),
            if flow { vec![] } else { vec![0] },
            "flow case {i} {s:?}"
        );

        p.bindings.to_mut()[0].id = [31, 23, 0, 1, 6][(seed as usize >> 16) % 5];
        node(&mut p, 0, Some(0), 1, 0);
        exemptions += positioned(&p, &boxes).0;
        count += 1;
    }
    eprintln!("exemptions {exemptions} offsets {valid_offsets}");
    assert!(
        exemptions > 0 && exemptions < count && valid_offsets > 0 && valid_offsets < count as u32
    );
    for op in [23, 35, 36, 39, 59, 43, 51, 46, 56] {
        assert!(
            CALLS[op].load(Relaxed) >= count as u32,
            "missing calls to {op}"
        );
    }
    println!("{count}/{count} passed");
}
