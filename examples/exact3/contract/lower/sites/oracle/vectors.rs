// Extra test module for private access. All reference bodies and tests are unchanged.
use crate::{CaptureSites, Profile, Sites};
use contract_syntax::Span;

fn bytes(data: &[u8]) -> String {
    format!(
        "b\"{}\"",
        data.iter()
            .map(|b| match b {
                b' '..=b'~' if !matches!(b, b'"' | b'\\') => (*b as char).to_string(),
                _ => format!("\\x{b:02x}"),
            })
            .collect::<String>()
    )
}

fn lower(source: &str, capture: CaptureSites) -> (exact_plan::Plan, Option<Sites>) {
    let file = contract_syntax::parse(source).unwrap();
    let checked = contract_types::check_all(&file, true, crate::tags::style, None).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    crate::lower_all(&checked, &analysis, None, capture, Profile::Web, None).unwrap()
}

fn check(sites: &Sites, count: usize) {
    let mut result = String::new();
    if let Err(e) = sites.check_regions(count, Span::default()) {
        result = format!("{}{}", e.id, e.message);
    }
    println!(
        "VECTOR region cl_sites_test_counts(n: {count}, owners: {}, spans: {}, expected: {})",
        sites.regions.len(),
        sites.region_spans.len(),
        bytes(result.as_bytes())
    );
}

#[test]
fn harvest_sites() {
    selection_vectors::collect();
    maps();
    declaration_vectors();
    for source in [FOUR_ARMS, SELECTIVE_MATCH] {
        let (plan, sites) = lower(source, CaptureSites::Mapped);
        let sites = sites.unwrap();
        let n = plan.regions.len();
        check(&sites, n);
        if source == FOUR_ARMS {
            for (owners, spans) in [(2, 2), (1, 0), (0, 1)] {
                let mut cut = sites.clone();
                for _ in 0..owners {
                    cut.regions.remove(2);
                }
                for _ in 0..spans {
                    cut.region_spans.remove(2);
                }
                check(&cut, n);
            }
            for count in [u32::MAX as usize + 1, usize::MAX] {
                check(&sites, count);
            }
            let mut rng = 1243u32;
            for count in [0, 1, 5, 10, 99, 100, u32::MAX] {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                let mut cut = sites.clone();
                cut.regions.truncate((rng % 6) as usize);
                cut.region_spans.truncate(((rng >> 8) % 6) as usize);
                check(&cut, count as usize);
            }
        }
    }
}

fn words(xs: &[u32]) -> String {
    bytes(&xs.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}

fn maps() {
    use crate::{Origin, Written};
    use contract_syntax::{Instance, Node};
    use exact_plan::{BindingKind, BindingsRow};
    use CaptureSites::*;
    const NO: u32 = u32::MAX;
    let file = contract_syntax::parse(FOUR_ARMS).unwrap();
    let ex = contract_syntax::expand_mapped(&file).unwrap();
    for (tag, omissions, mode) in [
        (0, false, None),
        (1, false, Mapped),
        (2, false, WithOmissions),
        (3, false, Admission),
        (4, false, Verification),
        (5, false, Selection),
        (6, false, Publication { omissions: false }),
        (6, true, Publication { omissions: true }),
    ] {
        let map = Sites::declared(&file, &ex, mode);
        let mask = map.capture_omissions as u32
            + 2 * map.captures_callers() as u32
            + 4 * map.surface_signatures.is_some() as u32
            + 8 * map.binding_spans.is_some() as u32
            + 16 * map.translations.is_some() as u32
            + 32 * (mode == Selection) as u32;
        println!("VECTOR capture cl_sites_capture(tag: {tag}, omissions: {omissions})=={mask} and cl_capture_sites_is_mapped({tag})=={} and cl_sites_captures_callers({})=={}",mode.is_mapped(),map.capture_uses,map.captures_callers());
    }
    for mapped in [true, false] {
        let n = if CaptureSites::from(mapped) == WithOmissions {
            2
        } else {
            0
        };
        println!("VECTOR capture cl_capture_sites_from({mapped})=={n}");
    }
    let written = Written {
        span: Span::point(4, 5),
        name: "color".into(),
    };
    let class = Origin::Class("Été".into(), Some(written.clone()));
    let fold = |o: Origin| Origin::Folded {
        base: Some(Box::new(o)),
        parts: vec![],
    };
    for (path, name, origin) in [
        (vec![0], "", Origin::Own(Some(written.clone()))),
        (vec![1], "Été", class.clone()),
        (vec![2], "", Origin::Tag),
        (
            vec![4],
            "",
            Origin::Folded {
                base: Option::None,
                parts: vec![],
            },
        ),
        (vec![4, 4, 1], "Été", fold(fold(class.clone()))),
        (
            vec![4, 3, 1],
            "Été",
            fold(Origin::State {
                of: Box::new(class),
                state: "hover",
                span: written.span,
            }),
        ),
    ] {
        let index = origin
            .written()
            .map_or(NO, |_| u32::try_from(path.len()).unwrap() - 1);
        println!(
            "VECTOR origin cl_sites_test_origin(path: {}, name: {}, expected: {}, index: {index})",
            bytes(&path),
            bytes(name.as_bytes()),
            bytes(origin.label().as_bytes())
        );
    }
    let mut sites = Sites::declared(&file, &ex, Mapped);
    let span = Span::point(89, 4);
    let end = Span::point(94, 8);
    for &(tag, active, extent) in &[(NO, NO, false), (1, NO, true), (1, 0, false), (1, 9, true)] {
        let tag_id = ex.region_instances.get(&tag).copied().unwrap_or(NO);
        if extent {
            sites.extents.insert(span, end);
        } else {
            sites.extents.remove(&span);
        }
        sites.region(tag, span, (active != NO).then_some(active));
        let (a, b) = sites.region_spans.last().unwrap();
        println!("VECTOR owner cl_sites_test_region(start: {}, active: {active}, tagged: {tag_id}, extent: {}, owner: {}, end: {})",
            a.line,if extent {end.line}else{NO},sites.regions.last().unwrap(),b.line);
    }
    let body = &file.components[0];
    // E13. Supplied parent IDs are offsets, independent of the row count.
    for parent in [0, 1, 5, u32::MAX - 2, u32::MAX - 1] {
        let mut job = sites.clone();
        let mut child = Instance {
            component: "Child".into(),
            parent: Option::None,
            span: Option::None,
        };
        job.instances = vec![child.clone()];
        child.parent = Some(parent);
        let base = job.shared_body(body, Some(&[child]));
        assert_eq!(base, 1);
        let actual = job.instances[1].parent.unwrap();
        println!("VECTOR body cl_sites_test_body(base: {base}, supplied: true, capture: false, rows: {}, expected: {})", words(&[1, parent, NO]), words(&[1, actual, NO]));
    }
    for (count, parent) in [(0usize, NO), (1, NO), (2, NO - 1)] {
        let child = Instance {
            component: "Child".into(),
            parent: Some(parent),
            span: Option::None,
        };
        let mut job = sites.clone();
        job.instances = vec![child.clone(); count];
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            job.shared_body(body, Some(&[child]))
        }));
        let fits = result.is_ok();
        assert_eq!(fits, count == 0);
        if fits {
            assert_eq!(job.instances[0].parent, Some(NO));
        }
        println!("VECTOR parents cl_sites_parent_fits(base: {count}, parent: {parent})=={fits}");
    }
    let supplied = [
        Instance {
            component: "A".into(),
            parent: Option::None,
            span: Option::None,
        },
        Instance {
            component: "B".into(),
            parent: Some(0),
            span: Some(span),
        },
        Instance {
            component: "C".into(),
            parent: Some(1),
            span: Some(end),
        },
    ];
    for (provided, capture) in [(true, false), (false, true), (false, false)] {
        sites.capture_uses = capture;
        let base = sites.shared_body(body, provided.then_some(&supplied));
        let input: Vec<_> = if provided {
            supplied
                .iter()
                .enumerate()
                .flat_map(|(i, row)| {
                    [
                        u32::try_from(i).unwrap() + 1,
                        row.parent.unwrap_or(NO),
                        row.span.map_or(NO, |s| s.line),
                    ]
                })
                .collect()
        } else {
            Node::walk(&body.view)
                .flat_map(|n| match n {
                    Node::Use { span, .. } => [1, NO, span.line],
                    _ => [NO; 3],
                })
                .collect()
        };
        let result: Vec<_> = sites.instances[base as usize..]
            .iter()
            .enumerate()
            .flat_map(|(i, row)| {
                [
                    u32::try_from(i).unwrap() + provided as u32,
                    row.parent.unwrap_or(NO),
                    row.span.map_or(NO, |s| s.line),
                ]
            })
            .collect();
        println!("VECTOR body cl_sites_test_body(base: {base}, supplied: {provided}, capture: {capture}, rows: {}, expected: {})",words(&input),words(&result));
    }
    let bindings: Vec<_> = [(1, 255), (0, 9), (1, 0), (1, 256), (1, 1), (1, 65535)]
        .into_iter()
        .map(|(k, id)| BindingsRow {
            kind: if k == 1 {
                BindingKind::Style
            } else {
                BindingKind::Prop
            },
            id,
            expr: Default::default(),
            written: true,
        })
        .collect();
    let input: Vec<_> = bindings
        .iter()
        .flat_map(|b| [b.kind as u32, b.id as u32])
        .collect();
    for n in [0, 2, 4, 6] {
        let origins: Vec<_> = (0..n)
            .map(|i| Origin::Class(i.to_string(), Option::None))
            .collect();
        let node =
            crate::sites::node_site(span, 17, Some(3), Option::None, &bindings, &origins, vec![]);
        let result: Vec<_> = node
            .rows
            .iter()
            .flat_map(|(id, o)| [*id as u32, o.label()[6..].parse().unwrap()])
            .collect();
        println!(
            "VECTOR styles cl_sites_test_styles(rows: {}, origins: {n}, expected: {})",
            words(&input),
            words(&result)
        );
        println!(
            "VECTOR node cl_sites_test_node(span: {}, instance: {}, parent: {}, end: {})",
            span.line,
            node.instance,
            node.parent.unwrap(),
            node.end.line
        );
    }
}

fn declaration_vectors() {
    use crate::{Origin, Written};
    use contract_syntax::{Attr, Expr};
    use exact_plan::{
        asm::{Arg, Asm},
        builder::PlanBuilder,
        ActionsId, BindingKind, BindingsRow, EventKind, Opcode,
    };
    let file=contract_syntax::parse("component App\n  state count = 0\n  resource r = foo() as shape string else fallback()\n  resource b = bar() as shape string else empty()\n  resource c = bar() as shape string\n  view\n    text \"A\"\n").unwrap();
    let mut ex = contract_syntax::expand_mapped(&file).unwrap();
    for name in ["r@a@é", "@Lead", "Lead", "Tail@", "@", "é@🦀"] {
        ex.root.resources[0].name = name.into();
        ex.state_instances[0] = 4;
        let sites = Sites::declared(&file, &ex, CaptureSites::Admission);
        let mut rows = vec![];
        let mut text = String::new();
        let mut add = |kind: u32, name: &str, span: Span, source: Option<&str>| {
            rows.extend([
                kind,
                u32::try_from(text.len()).unwrap(),
                u32::try_from(name.len()).unwrap(),
                span.line,
            ]);
            text.push_str(name);
            rows.extend([
                source.map_or(u32::MAX, |_| u32::try_from(text.len()).unwrap()),
                source.map_or(0, |s| u32::try_from(s.len()).unwrap()),
                u32::MAX,
            ]);
            text.push_str(source.unwrap_or_default());
        };
        for s in &ex.root.states {
            add(0, &s.name, s.span, None);
        }
        for r in &ex.root.resources {
            add(
                3,
                &r.name,
                r.span,
                r.placeholder.as_ref().map(|p| p.source.as_str()),
            );
        }
        let mut expected = vec![];
        let mut names = String::new();
        for (kind, list) in [(0, &sites.slots), (3, &sites.resources)] {
            for d in list {
                let start = u32::try_from(names.len()).unwrap();
                names.push_str(&d.name);
                let stop = u32::try_from(names.len()).unwrap();
                let end = stop - if d.name.ends_with("#else") { 5 } else { 0 };
                expected.extend([
                    kind,
                    start,
                    stop,
                    d.span.line,
                    d.instance,
                    d.component
                        .as_ref()
                        .map_or(u32::MAX, |s| end - u32::try_from(s.len()).unwrap()),
                    end,
                ]);
            }
        }
        println!(
            "VECTOR declared cl_sites_test_declared(rows: {}, text: {}, expected: {}, names: {})",
            words(&rows),
            bytes(text.as_bytes()),
            words(&expected),
            bytes(names.as_bytes())
        );
    }
    let mut b = PlanBuilder::new(0, 0);
    let mut asm = Asm::new();
    asm.bool(true);
    let lit = b.code(asm);
    let mut asm = Asm::new();
    asm.op(Opcode::LoadSlot, &[Arg::Idx(0)]);
    let dynamic = b.code(asm);
    let attrs: Vec<_> = ["press", "ignored", "change", "press"]
        .iter()
        .enumerate()
        .map(|(i, name)| Attr {
            name: name.to_string(),
            value: Expr::None(Span::default()),
            span: Span::point(u32::try_from(i).unwrap(), 1),
            written: i != 2,
        })
        .collect();
    let props: Vec<_> = [
        (0, 1, lit),
        (1, 3, dynamic),
        (0, 4, dynamic),
        (0, 4, dynamic),
        (0, 5, dynamic),
    ]
    .into_iter()
    .map(|(k, id, expr)| BindingsRow {
        kind: if k == 0 {
            BindingKind::Prop
        } else {
            BindingKind::Style
        },
        id,
        expr,
        written: true,
    })
    .collect();
    let origins: Vec<_> = (0..5)
        .map(|i| {
            if i == 4 {
                Origin::Tag
            } else {
                Origin::Own(Some(Written {
                    span: Span::point(i, 2),
                    name: "x".into(),
                }))
            }
        })
        .collect();
    for handlers in [false, true] {
        let h = [(EventKind::Press, ActionsId(0), &[][..])];
        let node = b.node(
            0,
            None,
            None,
            0,
            &props,
            if handlers { &h } else { &[] },
            None,
        );
        for literal in [true, false] {
            let mut s = Sites::declared(
                &file,
                &ex,
                if literal {
                    CaptureSites::Admission
                } else {
                    CaptureSites::Publication { omissions: false }
                },
            );
            if !handlers {
                for kind in [BindingKind::Prop, BindingKind::Style] {
                    let mut row = props[0];
                    row.kind = kind;
                    let len = u32::try_from(b.plan().code.len()).unwrap();
                    for (start, size) in [(len, 0), (len, 1), (u32::MAX, 1)] {
                        row.expr = exact_plan::Code {
                            offset: start,
                            len: size,
                        };
                        let mut scratch = s.clone();
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            scratch.record_bindings(node, b.plan(), &[], &[row], &origins);
                        }));
                        let refused = result.is_err();
                        assert_eq!(refused, kind == BindingKind::Prop && !literal && size != 0);
                        println!("VECTOR requests (cl_sites_literal_request(kind: {}, literal_props: {literal}, start: {start}, size: {size}, available: {len})==2)=={refused}", kind as u32);
                    }
                }
            }
            if literal && handlers {
                // Cross-kind collisions and repeated writes to each map.
                for event in [true, false] {
                    let mut sample = s.clone();
                    let mut prop = props[0];
                    prop.id = 0;
                    let press = &attrs[0];
                    assert_eq!(EventKind::from_name(&press.name).unwrap() as u32, 0);
                    let mut clicks = vec![press.clone(), press.clone()];
                    clicks[0].span = Span::point(19, 1);
                    clicks[1].span = Span::point(20, 1);
                    if !event {
                        clicks.clear();
                    }
                    let own = |line| {
                        Origin::Own(Some(Written {
                            span: Span::point(line, 1),
                            name: "x".into(),
                        }))
                    };
                    sample.record_bindings(
                        node,
                        b.plan(),
                        &clicks,
                        &[prop, prop],
                        &[own(9), own(10)],
                    );
                    let spans = sample.binding_spans.unwrap();
                    let mut result = vec![0, node.0, 0, spans.props[&(node.0, 0)].line];
                    if event {
                        result.extend([1, node.0, 0, spans.events[&(node.0, 0)].line]);
                    }
                    let events = if event {
                        vec![1, 0, 19, 1, 0, 20]
                    } else {
                        vec![]
                    };
                    println!("VECTOR bindings cl_sites_test_bindings(node: {}, literal: true, handlers: true, rows: {}, attrs: {}, expected: {})",node.0,words(&[0,0,9,1,0,0,10,1]),words(&events),words(&result));
                }
            }
            s.record_bindings(node, b.plan(), &attrs, &props, &origins);
            let spans = s.binding_spans.unwrap();
            let input: Vec<_> = props
                .iter()
                .zip(&origins)
                .map(|(p, o)| {
                    [
                        p.kind as u32,
                        p.id as u32,
                        o.written().map_or(u32::MAX, |v| v.span.line),
                        (p.expr == lit) as u32,
                    ]
                })
                .flatten()
                .collect();
            let events: Vec<_> = attrs
                .iter()
                .flat_map(|a| {
                    [
                        a.written as u32,
                        EventKind::from_name(&a.name).map_or(u32::MAX, |e| e as u32),
                        a.span.line,
                    ]
                })
                .collect();
            let output: Vec<_> = spans
                .props
                .iter()
                .map(|(&(n, id), s)| [0, n, id as u32, s.line])
                .chain(spans.events.iter().map(|(&(n, id), s)| [1, n, id, s.line]))
                .flatten()
                .collect();
            println!("VECTOR bindings cl_sites_test_bindings(node: {}, literal: {literal}, handlers: {handlers}, rows: {}, attrs: {}, expected: {})",node.0,words(&input),words(&events),words(&output));
        }
    }
}
