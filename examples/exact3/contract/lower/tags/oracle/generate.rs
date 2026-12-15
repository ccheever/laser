// The same lookup, projection, diagnostic and descriptor code as the fixed harvest.
use super::*;
mod k {
    include!("abi/catalog.rs");
}
include!("projection.rs");
include!("admission.rs");

fn draw(seed: &mut u64) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed as usize
}

fn descriptor(id: u32) -> Vec<u8> {
    if id == u32::MAX {
        return vec![];
    }
    let mut dst = [0; 1024];
    let n = k::cl_tags_entry(id, &mut dst).unwrap();
    dst[..n as usize].to_vec()
}

fn diagnosis(got: u64, dst: &[u8], want: Result<(), LowerError>, input: impl std::fmt::Debug) {
    match want {
        Ok(()) => assert_eq!(got, 0, "{input:?}"),
        Err(e) => {
            assert_eq!(got >> 32, u64::from(e.span.line), "{input:?}");
            let bytes = [e.id.as_bytes(), &[0], e.message.as_bytes()].concat();
            assert_eq!(&dst[..got as u32 as usize], bytes, "{input:?}");
        }
    }
}

fn expression(seed: &mut u64, text: &str) -> Expr {
    let at = Span::point(1, 1);
    let mut v = match draw(seed) % 12 {
        0 => Expr::None(at),
        1 => Expr::Ident("x".into(), at),
        2 => Expr::Call("f".into(), vec![], at),
        3 => Expr::Bool(false, at),
        _ => Expr::Str(text.into(), at),
    };
    for depth in 0..(draw(seed) % 8).saturating_sub(4) {
        let span = Span::point(depth as u32 + 2, 1);
        let other = match draw(seed) % 4 {
            0 => Expr::Str("none".into(), span),
            1 => Expr::Str("".into(), span),
            2 => Expr::None(span),
            _ => Expr::Ident("q".into(), span),
        };
        v = Expr::Ternary(
            Box::new(Expr::Bool(false, span)),
            Box::new(v),
            Box::new(other),
            span,
        );
    }
    v
}

fn validate(seed: &mut u64, extra: &str) {
    let tags = ["column", "row", "dialog", "view", "list", "list"];
    let name = tags[draw(seed) % tags.len()];
    let t = tags::tag(name).unwrap();
    let fixed = Stream::fixed(&t);
    let parent = draw(seed) % 2 == 1;
    let names = [
        "display",
        "position",
        "wrap-flow",
        "column-count",
        "columns",
        "column-rule-color",
        "virtualized",
        "scroll-start",
        "estimated-item-height",
        "estimated-item-width",
        "initial-item-count",
        "item-height",
        extra,
    ];
    let words = [
        "absolute",
        "relative",
        "both",
        "left",
        "flex",
        "grid",
        "block",
        "inline-grid",
        extra,
    ];
    let mut entries = vec![];
    let at = Span::default();
    for _ in 0..1 + draw(seed) % 8 {
        let key = names[draw(seed) % names.len()];
        let v = match draw(seed) % 8 {
            0 | 1 => Expr::Bool(draw(seed) % 2 == 0, at),
            2 => Expr::Number(f64::from_bits(draw(seed) as u64), at),
            3 => Expr::Number((draw(seed) % 69) as f64 - 2., at),
            4 => Expr::Ident("dynamic".into(), at),
            _ => Expr::Str(words[draw(seed) % words.len()].into(), at),
        };
        entries.push((key, v));
    }
    let (a, attrs) = packet(&entries);
    let mut dst = vec![0; extra.len() + 1024];
    let id = k::cl_tags_validate_list(name.as_bytes(), &a.data, &mut dst).unwrap();
    diagnosis(
        id,
        &dst,
        private::validate_list(name, &attrs, Span::point(a.data.len() as u32, 1)),
        (name, &entries),
    );
    let id = k::cl_tags_check_exclusion(&fixed.data, &a.data, parent, &mut dst).unwrap();
    diagnosis(
        id,
        &dst,
        private::check_exclusion(&t, &attrs, parent),
        (name, parent, &entries),
    );
    let len = k::cl_tags_flex_container(name.as_bytes(), &a.data, &mut dst).unwrap();
    assert_eq!(
        &dst[..len as usize],
        private::flex_container(name, &attrs)
            .unwrap_or_default()
            .as_bytes(),
        "{entries:?}"
    );
    let len =
        k::cl_tags_multicol_on_flex(name.as_bytes(), attrs[0].name.as_bytes(), &mut dst).unwrap();
    let (_, msg) = checked(private::multicol_on_flex(name, &attrs[0]));
    assert_eq!(hex(&dst[..len as usize]), msg, "{name} {entries:?}");
}

pub fn run() {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static CASE: AtomicU64 = AtomicU64::new(0);
    static STATE: AtomicU64 = AtomicU64::new(0);
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        eprintln!(
            "case {} seed {:016x}",
            CASE.load(Relaxed),
            STATE.load(Relaxed)
        );
        default(info);
    }));
    let mut seed = 0x5eed_1081_2f07_u64;
    let mut keys: Vec<_> = include_str!("keys.tsv")
        .lines()
        .map(|line| line.split_once('\t').unwrap().1)
        .collect();
    keys.extend(contract_lower::style_names::STYLE_NAMES.iter().map(|r| r.0));
    let special = [
        "outline",
        "resize",
        "list-style",
        "list-style-type",
        "listStyle",
        "text",
        "p",
        "flex",
        "column-gap",
    ];
    let fragments = [
        "", "\0", "\t", "\n", ":", ":hover ", ":active ", "x", "ß", "𐐷", "\u{2003}", "-", " ",
        "\u{7f}",
    ];
    let roles = [
        "", "\n", "\t", "\u{a0}", "\u{b}", "INPUT", "section", "widget", "bUtToN", "x", "roow",
        "none", "MENu", "\0", "\u{2003}",
    ];
    use contract_lower::tags::PropTy;
    for prop in exact_kernel_style::PropId::ALL {
        let want = match tags::prop_ty(prop) {
            PropTy::Str => 0,
            PropTy::Bool => 1,
            PropTy::Int => 2,
            PropTy::Float => 3,
        };
        assert_eq!(k::cl_tags_prop_ty(prop as u32).unwrap(), want);
    }
    let mut trees = 0x7eef_1081_2f07_u64;
    let mut counts = [0usize; 7];
    for i in 0..1_000_000 {
        CASE.store(i as u64, Relaxed);
        STATE.store(seed, Relaxed);
        let key = keys[draw(&mut seed) % keys.len()];
        let part = fragments[draw(&mut seed) % fragments.len()];
        let mut name = match draw(&mut seed) % 10 {
            0 => format!(":active {key}"),
            1 => format!("{part}{key}"),
            2 => format!("{key}{part}"),
            3 => special[draw(&mut seed) % special.len()].to_owned(),
            4 => key.to_ascii_uppercase(),
            5 => format!("{part}{}", draw(&mut seed)),
            _ => key.to_owned(),
        };
        if i % 1024 == 0 {
            name = "x".repeat([0, 2, 3, 63, 64, 65, 255, 256, 65535][i / 1024 % 9]);
        }
        let b = name.as_bytes();
        for (family, id) in [
            ("tag", k::cl_tags_tag(b)),
            ("attr", k::cl_tags_attr(b)),
            ("rename", k::cl_tags_renamed(b)),
            ("html", k::cl_tags_html_tag(b)),
        ] {
            assert_eq!(
                descriptor(id.unwrap()),
                answer(family, &name),
                "{family} {name:?}"
            );
        }
        assert_eq!(k::cl_tags_style(b).unwrap(), tags::style(&name), "{name:?}");
        assert_eq!(
            k::cl_tags_paragraph(b).unwrap(),
            private::paragraph(&name),
            "{name:?}"
        );
        counts[0] += 1;

        let attr = if i % 2 == 0 {
            special[draw(&mut seed) % special.len()]
        } else {
            &name
        };
        let word = match draw(&mut seed) % 5 {
            0 => "none".to_owned(),
            1 => format!("{part}NoNE{part}"),
            2 => String::new(),
            _ => name.clone(),
        };
        let v = expression(&mut seed, &word);
        let (data, nodes, _) = project(&v);
        let key = attr.as_bytes();
        let kind = match value_admission(attr) {
            None => 0,
            Some(ValueAdmission::Outline) => 1,
            Some(ValueAdmission::Resize) => 2,
            Some(ValueAdmission::ListMarker) => 3,
            Some(ValueAdmission::ListStyle) => 4,
        };
        assert_eq!(k::cl_tags_value_admission(key).unwrap(), kind, "{attr}");
        assert_eq!(
            k::cl_tags_requires_authored_value(key).unwrap(),
            requires_authored_value(attr)
        );
        let id = k::cl_tags_attr_valued(key, &data, &nodes).unwrap();
        assert_eq!(
            descriptor(id),
            target(tags::attr_valued(attr, &v)),
            "{attr} {v:?}"
        );
        let a = Attr {
            name: attr.to_owned(),
            value: v,
            span: Span::default(),
            written: true,
        };
        let mut dst = [0; 512];
        let n = k::cl_tags_rows(key, &data, &nodes, &mut dst).unwrap();
        assert_eq!(
            &dst[..n as usize],
            tags::rows(&a)
                .into_iter()
                .map(|r| r as u8)
                .collect::<Vec<_>>(),
            "{a:?}"
        );
        counts[1] += 1;

        let edit = match i % 5 {
            0 => name.clone(),
            1 => format!("{name}é"),
            2 => format!("{}{}", part, draw(&mut seed) % 100),
            3 => format!("{name}{}", "x".repeat(65)),
            _ => format!("{key:?}𐐷"),
        };
        let n = k::cl_spelling_similar_tag(edit.as_bytes(), &mut dst).unwrap();
        assert_eq!(
            &dst[..n as usize],
            spelling::similar_tag(&edit).unwrap_or_default().as_bytes(),
            "{edit:?}"
        );
        for style in [true, false] {
            let n = k::cl_spelling_similar_attr(edit.as_bytes(), style, &mut dst).unwrap();
            assert_eq!(
                &dst[..n as usize],
                spelling::similar_attr(&edit, style)
                    .unwrap_or_default()
                    .as_bytes(),
                "{edit:?} {style}"
            );
        }
        counts[2] += 1;

        let mut list = String::new();
        for _ in 0..draw(&mut seed) % 7 {
            list.push_str(roles[draw(&mut seed) % roles.len()]);
            list.push_str([" ", "\t", "\r\n", "", "\u{a0}"][draw(&mut seed) % 5]);
        }
        let v = expression(&mut seed, &list);
        let (data, nodes, spans) = project(&v);
        let status = k::cl_roles_check(&data, &nodes, &mut dst).unwrap();
        match roles::check(&v) {
            Ok(()) => assert_eq!(status, 0, "{v:?}"),
            Err(e) => {
                assert_eq!(spans[(status >> 32) as usize], e.span, "{v:?}");
                assert_eq!(
                    &dst[..status as u32 as usize],
                    e.message.as_bytes(),
                    "{v:?}"
                );
            }
        }
        counts[3] += 1;
        validate(&mut seed, &name);
        counts[4] += 1;

        let mut bad = (draw(&mut seed) as u64).to_le_bytes();
        bad[0] = i as u8;
        bad[7] = 0xff;
        assert!(std::str::from_utf8(&bad).is_err());
        for got in [
            k::cl_tags_tag(&bad),
            k::cl_tags_attr(&bad),
            k::cl_tags_renamed(&bad),
            k::cl_tags_html_tag(&bad),
            k::cl_spelling_similar_tag(&bad, &mut dst),
            k::cl_spelling_similar_attr(&bad, false, &mut dst),
        ] {
            assert_eq!(got.unwrap(), u32::MAX, "{bad:?}");
        }
        assert_eq!(
            k::cl_roles_check(&bad, &[1, 0, 8], &mut dst).unwrap(),
            u64::MAX,
            "{bad:?}"
        );
        assert_eq!(
            k::cl_tags_rows(b"outline", &bad, &[1, 0, 8], &mut dst).unwrap(),
            u32::MAX,
            "{bad:?}"
        );
        counts[5] += 1;
        tree_case(&mut trees, &name);
        counts[6] += 1;
    }
    for (name, n) in [
        "descriptors",
        "valued",
        "spelling",
        "roles",
        "validation",
        "invalid",
        "trees",
    ]
    .into_iter()
    .zip(counts)
    {
        println!("{name} {n}");
    }
}

fn tree_case(seed: &mut u64, extra: &str) {
    let at = Span::point(1, 1);
    let id = || Expr::Ident("v".into(), at);
    let lit = |s: &str| Expr::Str(s.into(), at);
    let element = |tag: &str, line, items: &[(&str, Expr)], children| Node::Element {
        tag: tag.to_owned(),
        positional: vec![],
        attrs: packet(items).1,
        children,
        span: Span::point(line, 1),
        instance: line % 3,
    };
    let mut children = vec![];
    for _ in 0..draw(seed) % 5 {
        let name = ["text", "strong", "em", "image", "row", "view", extra][draw(seed) % 7];
        let key = ["id", "contextTarget", "other"][draw(seed) % 3];
        let target = match draw(seed) % 3 {
            0 => id(),
            1 => lit("test"),
            _ => lit(extra),
        };
        let mut node = element(name, 1 + (draw(seed) % 7) as u32, &[(key, target)], vec![]);
        if draw(seed) % 3 == 0 {
            node = Node::When {
                tag: 1,
                cond: id(),
                then: vec![node],
                otherwise: vec![],
                span: at,
            };
        }
        children.push(node);
    }
    let tag = ["text", "link", extra][draw(seed) % 3];
    let parent = ["p", "paragraph", "row", extra][draw(seed) % 4];
    let terminal = draw(seed) % 2 == 0;
    let mut items = vec![];
    for _ in 0..draw(seed) % 4 {
        let key = ["href", "role", "href", extra][draw(seed) % 4];
        let value = match draw(seed) % 6 {
            0 => lit(""),
            1 => lit(extra),
            2 => id(),
            3 => Expr::Call("path".into(), vec![], at),
            4 => Expr::Template(
                vec![TemplatePart::Text(extra.into()), TemplatePart::Expr(id())],
                at,
            ),
            _ => Expr::Call("other".into(), vec![], at),
        };
        items.push((key, value));
    }
    let (mut lower, stream, attrs, want) = link_answer(tag, parent, &items, &children, terminal);
    let trace = tree::tree(&children, None);
    let choice = k::cl_tags_link_colour(
        tag.as_bytes(),
        parent.as_bytes(),
        &stream.data,
        &trace.data,
        &trace.rows,
        terminal,
    )
    .unwrap();
    assert_eq!(choice, want, "{tag:?} {parent:?} {items:?} {children:?}");
    let scope = Scope(draw(seed) % 2 == 0);
    let mut rows = vec![];
    lower.link_color(tag, Some(parent), &attrs, &children, &scope, 0, &mut rows);
    let request = k::cl_tags_link_color(choice as u32, 0).unwrap();
    assert_eq!(request, if want == 0 { u32::MAX } else { want as u32 });
    if request == u32::MAX {
        assert!(rows.is_empty());
    } else {
        let completion = if request == 1 || scope.0 { 1 } else { 2 };
        let row = k::cl_tags_link_color(choice as u32, completion).unwrap();
        assert_eq!(
            rows,
            (row != u32::MAX)
                .then_some((row, request))
                .into_iter()
                .collect::<Vec<_>>()
        );
    }

    let panel = ["view", "dialog", "row", extra][draw(seed) % 4];
    let pos = ["absolute", "relative", extra][draw(seed) % 3];
    let overflow = ["auto", "scroll", "visible", extra][draw(seed) % 4];
    let source = element("view", 11, &[("id", lit("test"))], vec![]);
    let panel = element(panel, 9, &[("position", lit(pos))], children);
    let nodes = [element(
        "view",
        10,
        &[("overflow", lit(overflow))],
        vec![source, panel],
    )];
    let trace = tree::tree(&nodes, Some(&lower));
    let mut boxes = vec![0; 7 * trace.keys.len()];
    let mut dst = vec![0; trace.keys.len()];
    let count =
        k::cl_tags_host_transform_recipients(&trace.data, &trace.rows, &mut boxes, &mut dst)
            .unwrap();
    let got = dst[..count as usize]
        .iter()
        .map(|&i| trace.keys[i as usize])
        .collect::<Vec<_>>();
    let want = private::host_transform_recipients(&lower, &nodes);
    assert!(got.into_iter().eq(want), "{nodes:?}");
}
