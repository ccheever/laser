use super::*;
use contract_types::Ty;
use serde_json::{Value, json};

fn attr(name: &str, value: Expr, span: Span) -> Attr {
    Attr {
        name: name.into(),
        value,
        span,
        written: true,
    }
}
fn place(line: u32) -> Span {
    Span::at(line, 3, 9, 0)
}
fn string(s: &str) -> Expr {
    Expr::Str(s.to_owned(), place(1))
}
fn choice(a: Expr, b: Expr) -> Expr {
    Expr::Ternary(Box::new(string("c")), Box::new(a), Box::new(b), place(1))
}
fn number() -> Expr {
    Expr::Number(8.0, place(1))
}
fn ty(t: Ty) -> u32 {
    match t {
        Ty::Unknown => 0,
        Ty::Option(_) => 1,
        Ty::String => 2,
        Ty::Number => 3,
        _ => panic!(),
    }
}
fn row(value: &str, element: usize, line: u32) -> Row {
    Row {
        attr: attr("padding", string(value), place(line)),
        places: vec![Place {
            element,
            ..Place::plain(place(line))
        }],
        computed: None,
        fonts: None,
        within: None,
    }
}
pub(crate) fn harvest(cases: &mut Vec<Value>) {
    let syntax = [
        (number(), vec![3]),
        (string("gap"), vec![2]),
        (choice(string("8px"), string("auto")), vec![4, 2, 2]),
        (
            choice(choice(number(), string("auto")), string("auto")),
            vec![4, 4, 3, 2, 2],
        ),
        (choice(number(), string("auto")), vec![4, 3, 2]),
        (choice(Expr::None(place(1)), number()), vec![4, 1, 3]),
        (Expr::Ident("x".into(), place(3)), vec![8]),
        (Expr::None(place(1)), vec![1]),
        (
            choice(Expr::Ident("x".into(), place(3)), string("auto")),
            vec![4, 8, 2],
        ),
    ];
    let typing = Typing::new(Default::default(), Default::default());
    let pushed = typing.pushed(|s| s.push_let("x", 0, Ty::Number));
    cases.push(json!([
        "rows_typing_eq",
        [1, 2, 1, 2],
        typing == typing.clone()
    ]));
    cases.push(json!(["rows_typing_eq", [1, 2, 2, 2], typing == pushed]));
    for (e, kinds) in &syntax {
        cases.push(json!(["rows_literal_ty", [kinds], ty(literal_ty(e))]));
        let result = typed(e, &typing);
        let refs = if kinds.contains(&8) {
            vec![255]
        } else {
            vec![]
        };
        let action = match result {
            Some(_) if kinds[0] == 4 => 4,
            Some(t) => ty(t),
            None => 0,
        };
        cases.push(json!(["rows_typed", [kinds, refs], action]));
        for name in [
            "font-family",
            "font",
            "font-style",
            "color",
            "border",
            "padding",
            "flex",
            "transition",
            "animation-name",
            "id",
        ] {
            let a = attr(name, e.clone(), place(2));
            let ids: Vec<_> = crate::tags::rows(&a).iter().map(|r| *r as u8).collect();
            let target = match crate::tags::attr_valued(&a.name, &a.value) {
                Some(crate::tags::AttrTarget::Flex) => 4,
                Some(crate::tags::AttrTarget::Shorthand) => 5,
                _ => 0,
            };
            let keep = kept(&a);
            cases.push(json!([
                "rows_kept",
                [name, target, ids, kinds],
                keep.map_or(0, |v| if v { 2 } else { 1 })
            ]));
            if e == &syntax[1].0 {
                cases.push(json!([
                    "rows_expanded",
                    [name, target],
                    expanded(&a).is_some()
                ]));
                let f = Fonts::of(
                    &Default::default(),
                    &[a.clone()],
                    false,
                    &Default::default(),
                )
                .unwrap();
                cases.push(json!(["rows_fonts_of", [name], !f.attrs.is_empty()]));
            }
            if let Some(computed) = keep {
                let one = Said {
                    attr: a,
                    fonts: None,
                    computed: computed.then(|| (Ty::String, typing.clone())),
                    within: None,
                    element: 0,
                    order: 1,
                    index: 0,
                };
                let groups = grouped(vec![one]);
                let mut ids = vec![];
                let mut slots = vec![];
                // The syntax projection enumerates result expressions in preorder.
                let mut stack = vec![e];
                while let Some(node) = stack.pop() {
                    slots.push(node);
                    if let Expr::Ternary(_, a, b, _) = node {
                        stack.push(b);
                        stack.push(a);
                    }
                }
                let mut leaves = vec![];
                written(e, &mut leaves);
                let whole = groups.first().is_some_and(|g| g.attr.value == *e)
                    && (computed
                        || matches!(name, "font" | "font-family")
                        || expanded(&groups[0].attr).is_some());
                if whole {
                    ids.extend([0, 0]);
                } else {
                    // Occurrences precede grouping. Preserve equal arms separately
                    // and check the number of published places against grouped().
                    assert_eq!(
                        groups.iter().map(|g| g.places.len()).sum::<usize>(),
                        leaves.len()
                    );
                    for value in leaves {
                        let ordinal = slots.iter().position(|v| std::ptr::eq(*v, value)).unwrap();
                        let group = groups.iter().find(|g| g.attr.value == *value).unwrap();
                        ids.extend([ordinal, if group.places[0].at == place(1) { 1 } else { 2 }]);
                    }
                }
                cases.push(json!(["rows_occurrences",[name,target,computed,kinds],{"ret":ids.len()/2,"dst":ids}]));
            }
        }
    }
    let mut keys = vec![];
    let mut attrs = vec![];
    for (i, (name, n, v, value)) in [
        ("color", 1, 1, "a"),
        ("color", 1, 1, "a"),
        ("color", 1, 2, "b"),
        ("width", 2, 1, "a"),
    ]
    .into_iter()
    .enumerate()
    {
        let span = place(i as u32 + 10);
        attrs.push(Said {
            attr: attr(name, Expr::Str(value.into(), span), span),
            fonts: None,
            computed: None,
            within: None,
            element: 0,
            order: i,
            index: 0,
        });
        keys.extend([n, 0, 0, 2, i, v]);
    }
    let groups = grouped(attrs);
    let mut ids = vec![0; 4];
    for (i, r) in groups.iter().enumerate() {
        for p in &r.places {
            ids[p.order] = i;
        }
    }
    cases.push(json!(["rows_grouped",[keys],{"ret":groups.len(),"dst":ids}]));
    let design = |gap: &str| {
        forma::parse(&format!(
            "forma t\n\ntheme\n  gap = {gap}\n  wide = {gap}\n  bad = #222222\n"
        ))
        .unwrap()
    };
    let after = design("#333333");
    let folding = forma::check_design(after.clone(), &super::super::vocab()).unwrap();
    for (rows, touched) in [
        (vec![row("bad", 6, 2), row("gap", 8, 2)], vec!["gap"]),
        (
            vec![row("wide", 8, 2), row("gap", 6, 2)],
            vec!["gap", "wide"],
        ),
        (
            vec![row("bad", 0, 2), row("wide", 0, 2)],
            vec!["bad", "wide"],
        ),
        (
            vec![row("wide", 0, 3), row("gap", 0, 2)],
            vec!["wide", "gap"],
        ),
        (vec![row("gap", 0, 2)], vec!["missing"]),
    ] {
        let reached = super::reached(&rows, &reach(&touched, &folding)).0;
        let verdicts = judged(&after, Some(&folding), &reached, &[], &[]).unwrap();
        let all: Vec<_> = rows.iter().collect();
        let prior = judged(&design("8px"), None, &all, &[], &[]).unwrap();
        let mut places = vec![];
        let mut errors = vec![u32::MAX; rows.len()];
        let mut before = vec![];
        let mut spans = vec![];
        let mut authored = vec![];
        let mut put = |s: Span| {
            if let Some(i) = spans.iter().position(|v| *v == s) {
                i as u32
            } else {
                spans.push(s);
                spans.len() as u32 - 1
            }
        };
        for (i, r) in rows.iter().enumerate() {
            let p = r.places[0];
            places.extend([
                i as u32,
                put(p.row),
                put(p.at),
                put(p.literal),
                p.element as u32,
                0,
                0,
            ]);
            before.push(matches!(prior[i], Ok(true)) as u8);
            if let Some(j) = reached.iter().position(|v| **v == *r) {
                errors[i] = put(verdicts[j].as_ref().unwrap_err().span);
                authored.push((p.row, p.element));
            }
        }
        let coords: Vec<_> = spans
            .iter()
            .flat_map(|s| [s.source_id, s.line, s.col, s.end_col])
            .collect();
        let needed: Vec<_> = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                r.places
                    .iter()
                    .any(|p| authored.contains(&(p.row, p.element)))
            })
            .map(|(i, _)| i)
            .collect();
        cases.push(json!(["rows_before", [errors, places], needed]));
        let broken = check(
            &rows,
            &touched,
            &after,
            &folding,
            || Some(design("8px")),
            &[],
            &[],
        );
        let first = first_failing(&rows, &touched, &after, &folding, &[], &[])
            .into_iter()
            .collect::<Vec<_>>();
        let output = |v: &[Broken]| {
            let mut ids = vec![];
            for b in v {
                ids.push(rows.iter().position(|r| r.attr == b.row).unwrap());
                ids.push(spans.iter().position(|s| *s == b.error.span).unwrap());
            }
            json!({"ret":v.len(),"dst":ids})
        };
        cases.push(json!([
            "rows_check",
            [errors, places, coords, before],
            output(&broken)
        ]));
        cases.push(json!([
            "rows_first_failing",
            [errors, places, coords, false],
            output(&first)
        ]));
    }
    let d =
        forma::parse("forma t\n\ntheme\n  gap = 10px\n  alias = gap\n  deep = alias\n").unwrap();
    let f = forma::check_design(d, &super::super::vocab()).unwrap();
    for root in [0, 1, 2, 3] {
        let words = ["gap", "alias", "deep", "other"];
        let touch = [words[root]];
        let hit = reach(&touch, &f);
        let ids: Vec<_> = words.iter().map(|s| hit.contains(*s) as u8).collect();
        let edges: Vec<_> = f
            .tokens
            .iter()
            .flat_map(|t| {
                t.names.iter().chain(&t.bases).map(|name| {
                    [
                        words.iter().position(|x| *x == name).unwrap(),
                        words.iter().position(|x| *x == t.name).unwrap(),
                    ]
                })
            })
            .flatten()
            .collect();
        cases.push(json!(["rows_reach",[[root],edges],{"ret":hit.len(),"hit":ids}]));
        for computed in [false, true] {
            let left = Left {
                words: ["deep".into()].into_iter().collect(),
                roles: ["other".into()].into_iter().collect(),
                computed,
            };
            cases.push(json!([
                "rows_left_reaches",
                [computed, ids, [2], [3]],
                left.reaches(&touch, &f)
            ]));
        }
        let rows = [row("alias", 0, 2)];
        cases.push(json!([
            "rows_reached",
            [false, false, false, false, [], ids, [1]],
            !super::reached(&rows, &hit).0.is_empty()
        ]));
    }
}

pub(crate) fn timestamps(cases: &mut Vec<Value>) {
    let file = std::env::temp_dir().join(format!("dr-mtime-{}", std::process::id()));
    std::fs::write(&file, b"face").unwrap();
    let m = std::fs::metadata(&file).unwrap();
    let time = m.modified().unwrap();
    let path = file.canonicalize().unwrap();
    for (recorded, now, modified) in [
        (Some(time), 0, 0),
        (Some(time + std::time::Duration::from_secs(3)), 0, 1),
        (None, 1, 0),
    ] {
        let d = Declared::new(
            Default::default(),
            vec![(file.clone(), path.clone(), m.len(), recorded)],
        );
        cases.push(json!([
            "rows_stale",
            [0, 0, 4, 4, now, modified],
            d.stale()
        ]));
    }
    std::fs::remove_file(&file).unwrap();
    let d = Declared::new(Default::default(), vec![(file, path, 4, Some(time))]);
    cases.push(json!(["rows_stale", [0, u64::MAX, 4, 0, 0, 0], d.stale()]));
}

// Compare refusal order against the original private sorter. The seeded
// cases include ties, repeated places, style/own collisions and relocation.
pub(crate) fn ordering(cases: &mut Vec<Value>) {
    let mut seed = 0x5195_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 24
    };
    let spans: Vec<_> = (0..36)
        .map(|i| Span::at(1 + i / 6, 1 + i % 6, 4 + i % 6, i % 3))
        .collect();
    let coords: Vec<_> = spans
        .iter()
        .flat_map(|s| [s.source_id, s.line, s.col, s.end_col])
        .collect();
    for case in 0..18 {
        let mut places = vec![];
        let mut rows = vec![];
        let mut after = vec![];
        for i in 0..5u32 {
            let mut r = row("gap", 0, 2);
            r.places.clear();
            for j in 0..2u32 {
                let base = i * 6 + j * 3;
                let element = if i % 2 == 0 { 0 } else { next() % 4 + 1 };
                let index = next() % 3;
                let order = next() % 5;
                places.extend([i, base, base + 1, base + 2, element, order, index]);
                r.places.push(Place {
                    row: spans[base as usize],
                    at: spans[base as usize + 1],
                    literal: spans[base as usize + 2],
                    element: element as _,
                    order: order as _,
                    index: index as _,
                });
            }
            rows.push(r);
            after.push(match (case + i) % 3 {
                0 => i * 6 + 2,
                1 => i * 6 + 1,
                _ => 33,
            });
        }
        let failing = rows
            .iter()
            .zip(&after)
            .map(|(r, &p)| {
                (
                    r,
                    LowerError {
                        id: "test",
                        message: "reached".into(),
                        span: spans[p as usize],
                    },
                )
            })
            .collect();
        let ordered = in_order(failing, |_| false);
        let mut ids = vec![];
        for b in ordered {
            ids.push(
                places
                    .chunks_exact(7)
                    .position(|p| spans[p[1] as usize] == b.row.span)
                    .unwrap(),
            );
            ids.push(spans.iter().position(|s| *s == b.error.span).unwrap());
        }
        cases.push(
            json!(["rows_check",[after,places,coords,[1,1,1,1,1]],{"ret":ids.len()/2,"dst":ids}]),
        );
    }
}

pub(crate) fn materialize(cases: &mut Vec<Value>) {
    let mut keys = vec![];
    let mut attrs = vec![];
    let mut offers = vec![];
    let none = u32::MAX;
    for (i, key) in [1, 2, 1, 2, 3, 1].into_iter().enumerate() {
        let line = i as u32 + 10;
        let v = Expr::Str(format!("v{key}"), place(line + 20));
        attrs.push(Said {
            attr: attr("color", v, place(line)),
            fonts: None,
            computed: None,
            within: None,
            element: i + 1,
            order: i,
            index: i + 2,
        });
        keys.extend([1, 0, 0, 2, line + 20, key]);
        offers.extend([
            i as u32,
            none,
            none,
            none,
            i as u32 + 1,
            i as u32,
            i as u32 + 2,
            line,
        ]);
    }
    let groups = grouped(attrs);
    let mut ids = vec![0; 6];
    let mut rows = vec![];
    let mut places = vec![];
    for (i, r) in groups.iter().enumerate() {
        let lo = places.len() / 6;
        for p in &r.places {
            ids[p.order] = i;
            places.extend([
                p.row.line,
                p.at.line,
                p.literal.line,
                p.element as _,
                p.order as _,
                p.index as _,
            ]);
        }
        rows.extend([
            r.attr.span.line - 10,
            lo as u32,
            none,
            none,
            none,
            places.len() as u32 / 6,
        ]);
    }
    cases.push(json!(["rows_materialize",[keys,offers],{"ret":groups.len(),"ids":ids,"rows":rows,"places":places}]));
}

// Exercise the numeric keys through original grouping. Printed numbers
// and whole expressions intentionally use different equality relations.
pub(crate) fn packets(cases: &mut Vec<Value>) {
    let mut bits = vec![
        0u64,
        1 << 63,
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        f64::NAN.to_bits(),
        0xfff8000000000032,
        1,
        1,
        1 << 63,
        f64::NAN.to_bits(),
    ];
    let mut seed = 719u64;
    for _ in 0..10 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        bits.extend([seed, seed]);
    }
    for mode in [1u64, 2] {
        let mut entries = vec![];
        let mut cells = vec![0u64, 7];
        let mut labels = vec![];
        let mut offers = vec![];
        let mut sites = vec![];
        for (i, &raw) in bits.iter().enumerate() {
            let name = if mode == 1 { "font-family" } else { "color" };
            let e = Expr::Number(f64::from_bits(raw), place(1));
            entries.push(Said {
                attr: attr(name, e, place(2)),
                fonts: None,
                computed: None,
                within: None,
                element: 0,
                order: i,
                index: 0,
            });
            cells.extend([mode, raw]);
            labels.extend([0, 0, 0, if mode == 1 { 0 } else { 2 }, i + 1, i + 1]);
            offers.extend([i as u32, u32::MAX, u32::MAX, u32::MAX, 0, i as u32, 0, 0]);
            sites.push(1);
        }
        let grouped = grouped(entries);
        let mut payload = vec![0; bits.len() + 1];
        let mut ids = vec![0; bits.len()];
        let mut rows = vec![];
        let mut places = vec![];
        for (group, g) in grouped.iter().enumerate() {
            let lo = places.len() / 6;
            for p in &g.places {
                ids[p.order] = group;
                payload[p.order + 1] = g.places[0].order + 1;
                places.extend([0, 0, 1, 0, p.order, 0]);
            }
            rows.extend([
                g.places[0].order as u32,
                lo as u32,
                u32::MAX,
                u32::MAX,
                u32::MAX,
                places.len() as u32 / 6,
            ]);
        }
        let ends = (1..=payload.len()).collect::<Vec<_>>();
        cases.push(json!(["rows_identify", [cells, ends], payload]));
        let mut keys = labels.clone();
        for row in keys.chunks_exact_mut(6) {
            row[4] = 1;
            row[5] = payload[row[5]];
        }
        sites.insert(0, 0);
        cases.push(json!(["rows_capture",[cells,ends,sites,labels,offers],
            {"ret":grouped.len(),"payload":payload,"keys":keys,"groups":ids,"rows":rows,"places":places}]));
    }

    let d =
        forma::parse("forma t\n\ntheme\n  gap = 10px\n  alias = gap\n  deep = alias\n").unwrap();
    let f = forma::check_design(d, &super::super::vocab()).unwrap();
    let terms = ["gap", "alias", "deep", "other", "a.b", "é", "a.b-3", ""];
    let mut seed = 17usize;
    for iteration in 0..23 {
        let touched = vec![terms[iteration % terms.len()]; iteration % 3 + 1];
        let closure = reach(&touched, &f);
        let mut strings = touched.clone();
        for t in &f.tokens {
            for s in t.names.iter().chain(&t.bases) {
                strings.extend([s.as_str(), t.name.as_str()]);
            }
        }
        let prefix = strings.len();
        let mut meta = vec![];
        let mut chosen = vec![];
        let mut text = strings.concat();
        let mut ends = vec![];
        let mut pos = 0;
        for s in &strings {
            pos += s.len();
            ends.push(pos);
        }
        for i in 0..8 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let name = terms[(seed >> 15) % terms.len()];
            let full = format!("({name}), {}!", terms[i]);
            let (flags, accepted) = if i % 3 == 0 {
                let left = Left {
                    words: [name.to_owned()].into_iter().collect(),
                    roles: Default::default(),
                    computed: iteration % 5 == 1,
                };
                text += name;
                (
                    8 + 2 * usize::from(left.computed),
                    left.reaches(&touched, &f),
                )
            } else {
                text += &full;
                (
                    0,
                    !super::reached(&[row(&full, 0, 3)], &closure).0.is_empty(),
                )
            };
            ends.push(text.len());
            meta.extend([flags, 0, ends.len()]);
            if accepted {
                chosen.push(i);
            }
        }
        cases.push(json!(["rows_select",[text,ends,touched.len(),(prefix-touched.len())/2,false,[],meta],
            {"ret":chosen.len(),"dst":chosen,"cap_dst":8,"ids":[],"cap_ids":prefix,"hit":[],"cap_hit":prefix,
            "words":[],"cap_words":text.len()+1}]));
    }
    for name in ["x", "y"] {
        let v = Expr::Let {
            name: "x".into(),
            value: Box::new(number()),
            body: Box::new(Expr::Ident(name.into(), place(2))),
            span: place(3),
        };
        let mut out = vec![];
        super::super::leaves(&v, &mut vec![], &mut out);
        let numeric = out.iter().all(|v| matches!(v, Expr::Number(..)));
        let node = if numeric { 0 } else { 1 };
        cases.push(
            json!(["rows_leaf_order",[[0,120,0,name.as_bytes()[0]],[1,2],[0,2,0,0,3,1,0,0,2,0,0,1]],
            {"ret":(u64::from(numeric)<<32)+1,"leaves":[node],"work":[],"cap_work":15,
            "nodes":[],"cap_nodes":12,"names":[],"cap_names":2}]),
        );
    }
}
