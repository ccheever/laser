// Compiled under cfg(test) inside a disposable Exact3 grid crate. The
// three reference files are copied before applying the overlay.
use super::*;
#[path = "reference_placement.rs"]
mod old;
#[path = "reference_named_lines.rs"]
mod old_names;
#[path = "reference_repeat.rs"]
mod old_repeat;

fn line(seed: u32, shape: u32, width: i32) -> [GridLine; 2] {
    use GridLine::*;
    let n = (seed % width as u32) as i32;
    let span = Span(1 + shape % 5);
    match seed % 10 {
        0 => [Line(n + 1), span],
        1 => [span, Line(-n - 1)],
        2 => [Line(n + 1), Line(n - 2)],
        3 => [Auto, Line(n + 1)],
        4 => [Line(n + 1), Line(n + 1)],
        5 => [span, Auto],
        6 => [Auto, span],
        _ => [Auto, Auto],
    }
}

#[test]
fn same_credits_order_coverage_and_ranges() {
    use GridLine::*;
    for case in 0u32..256 {
        let axis = if case & 1 == 0 {
            GridFlowAxis::Row
        } else {
            GridFlowAxis::Column
        };
        let packing = if case & 2 == 0 {
            GridPacking::Sparse
        } else {
            GridPacking::Dense
        };
        let flow = GridAutoFlow { axis, packing };
        let columns = [2, 63, 64, 65, 128, 196, 9, 16][case as usize / 4 % 8];
        let rows = 8;
        let mut tree = SimpleTree::default();
        let root = tree.insert(
            None,
            BoxStyle {
                display: Display::Grid,
                ..Default::default()
            },
        );
        let mut rng = case.wrapping_mul(191);
        let mut sample = || {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            rng >> 8
        };
        for i in 0..46 {
            let mut style = BoxStyle::default();
            style.order = (sample() % 5) as i32 - 2;
            if i % 17 == 16 {
                style.position = Position::Absolute;
            }
            style.grid_item.placement = if i == 0 && case % 8 < 4 {
                [[Line(1), Span(130)], [Line(-11), Span(3)]]
            } else if i == 44 && case % 8 == 2 {
                [[Auto, Span(70)], [Auto, Span(3)]]
            } else if i == 44 && case % 8 == 3 {
                [[Auto, Span(3)], [Auto, Span(70)]]
            } else if i == 40 && case % 7 == 2 {
                [[Line(i32::MIN), Auto], [Auto, Auto]]
            } else {
                [
                    line(sample(), sample(), columns),
                    line(sample(), sample(), rows),
                ]
            };
            tree.insert(Some(root), style);
        }
        let arena = FragmentArena::default();
        let ctx = StepContext {
            prior: None,
            tree: &tree,
            arena: &arena,
            node: root,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let size = [columns as usize, rows as usize];
        let limit = if case % 5 == 1 {
            Some(columns.max(rows) as u32)
        } else {
            None
        };
        let mut r = old::Placement::new(size, flow, BoxChildren::new(root), 46, limit).unwrap();
        let mut k = Placement::new(size, flow, BoxChildren::new(root), 46, limit).unwrap();
        r.coverage = [Some(BTreeMap::new()), Some(BTreeMap::new())];
        k.coverage = r.coverage.clone();
        let mut paid = 0;
        loop {
            let (a, b) = (r.step(&ctx), k.step(&ctx));
            assert_eq!(a, b, "case {case} credit {paid}");
            paid += 1;
            assert!(paid < 100000, "nontermination case {case}");
            assert_eq!(
                (r.first, r.end),
                (k.first, k.end),
                "case {case} credit {paid}"
            );
            assert_eq!(r.coverage, k.coverage, "case {case} credit {paid}");
            if a.is_err() {
                break;
            }
            if a == Ok(true) {
                assert_eq!(r.items.len(), k.items.len());
                assert_eq!(r.out_of_flow, k.out_of_flow);
                for (x, y) in r.items.iter().zip(&k.items) {
                    assert_eq!(x.node, y.node, "case {case}");
                    for axis in 0..2 {
                        assert_eq!(
                            x.range(axis, r.first[axis]),
                            y.range(axis, k.first[axis]),
                            "case {case}"
                        );
                    }
                }
                let lines = [
                    Auto,
                    Line(i32::MIN),
                    Line(-5),
                    Line(-1),
                    Line(0),
                    Line(3),
                    Line(i32::MAX),
                    Span(0),
                    Span(4),
                    Span(u32::MAX),
                ];
                for i in 0..2 {
                    for a in lines {
                        for b in lines {
                            assert_eq!(
                                r.positioned_lines(i, [a, b]),
                                k.positioned_lines(i, [a, b])
                            );
                        }
                    }
                }
                assert_eq!(k.step(&ctx), Ok(true));
                break;
            }
        }
        r.retire(&arena);
        k.retire(&arena);
    }
}

#[test]
fn count_fit_and_track_identity_per_credit() {
    let calc = CalcTable::default();
    let kind = QuestionKind::Layout(ConstraintSpace::default());
    for id in 0..256 {
        let px = |x| GridTrackSize::Length(LengthValue::Px(x));
        let mut style = BoxStyle::default();
        style.grid.columns = vec![px(4.), px(9.)];
        style.gap[0] = LengthValue::Px((id % 5) as f32 - 2.);
        style.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
            at: id % 4,
            tracks: vec![px(if id % 9 == 0 { 0. } else { 12. }), px(1.5)][..id / 2 % 3].to_vec(),
            fit: id % 2 == 0,
        });
        let mut geometry = BoxGeometry::new(&style, &kind, &calc).unwrap();
        let limit = LayoutUnit::from_raw([0, 49, 1245, 4018, 8000, 12345, i32::MAX][id / 4 % 7]);
        geometry.basis[0] = (id / 7 % 3 == 0).then_some(limit);
        geometry.limits[0] = match id / 7 % 3 {
            1 => [limit, LayoutUnit::MAX],
            2 => [LayoutUnit::ZERO, limit],
            _ => [LayoutUnit::ZERO, LayoutUnit::MAX],
        };
        let mut r = old_repeat::RepeatPlan::default();
        let mut k = RepeatPlan::default();
        let group = style.grid_container.auto_repeat[0].as_ref();
        for tick in 0..8 {
            let (x, y) = (
                r.step(&style, 0, &geometry, &calc),
                k.step(&style, 0, &geometry, &calc),
            );
            assert_eq!(x, y, "case {id} credit {tick}");
            if x.is_err() {
                break;
            }
            assert_eq!(k.count(2), r.count(2));
            assert_eq!(k.fit_range(group), r.fit_range(group));
            if x == Ok(true) {
                for index in -1..=r.count(2) as i64 + 1 {
                    assert_eq!(
                        r.track(index, &style.grid.columns, group),
                        k.track(index, &style.grid.columns, group)
                    );
                }
                break;
            }
            assert!(tick < 7);
        }
        assert_eq!(
            old_repeat::auto_repeat_count(&style, 0, &kind, &calc),
            auto_repeat_count(&style, 0, &kind, &calc)
        );
    }
}

#[test]
fn named_edges_keywords_and_signed_boundaries() {
    let words = [
        "",
        " ",
        "auto",
        "Auto",
        "-1",
        "0",
        "+7",
        "--",
        "--a",
        "a",
        "a-start",
        "span",
        "span 1",
        "span -3",
        "span a",
        "a span",
        "span 2 a",
        "span a 2",
        "a 2",
        "2 a",
        "-2 a",
        "unknown",
        "1 2 a",
        "a b",
        "a span 4",
        "span 4294967295",
        "-2147483648",
        "2147483647",
        "span 2147483648 a",
        "2147483648",
        "é",
        "span\t2\na",
    ];
    for &word in &words {
        assert_eq!(old_names::valid_name(word), named_lines::valid_name(word));
    }
    for count in [1, 3, 64] {
        let t = "[a-start] repeat(auto-fit, [a] 2px [a] 3px [b]) [x] 1fr [a-end]";
        let (a, r) = old_names::GridLineNames::split_repeated_template(t, count).unwrap();
        let (b, k) = GridLineNames::split_repeated_template(t, count).unwrap();
        assert_eq!(a, b);
        for x in words {
            for y in words {
                for n in [0, 2, usize::MAX] {
                    for allow in [true, false] {
                        assert_eq!(
                            r.resolve_pair([x, y], n, allow),
                            k.resolve_pair([x, y], n, allow),
                            "{x:?} / {y:?} at {n}"
                        );
                    }
                }
            }
        }
        let limits = [i32::MIN, -4, -1, 0, 1, 2, 57, i32::MAX - 1, i32::MAX];
        for x in limits {
            for n in limits {
                for t in limits {
                    for flag in [true, false] {
                        assert_eq!(
                            r.resolve_span_from(x, n, "a", flag, t),
                            k.resolve_span_from(x, n, "a", flag, t)
                        );
                        assert_eq!(
                            r.resolve_nth("a", x, t, flag),
                            k.resolve_nth("a", x, t, flag)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn long_tokens_split_inside_names_nesting_and_utf8() {
    for n in [65534, 65535, 65536, 65537, 131073] {
        let prefix = "p".repeat(n);
        for tail in ["0", "-", "0z", "%", "é", " auto"] {
            let key = format!("{prefix}{tail}");
            assert_eq!(old_names::valid_name(&key), named_lines::valid_name(&key));
        }
        for tail in [
            "( ) [x] 5px",
            "(a b",
            "💡 [q] 5px",
            "(z [q] 2px) [n]",
            " 2px [q]",
        ] {
            let template = format!("{prefix}{tail}");
            let a = old_names::GridLineNames::split_template(&template);
            let b = GridLineNames::split_template(&template);
            if let (Ok((_, ra)), Ok((_, kb))) = (&a, &b) {
                for name in ["x", "q", "n"] {
                    for n in [-1, 1, 2] {
                        assert_eq!(
                            ra.resolve_nth(name, n, 0, false),
                            kb.resolve_nth(name, n, 0, false)
                        );
                    }
                }
            }
            assert_eq!(a.map(|(t, _)| t), b.map(|(t, _)| t));
        }
    }
}

fn context<'a>(tree: &'a SimpleTree, root: NodeKey, arena: &'a FragmentArena) -> StepContext<'a> {
    StepContext {
        prior: None,
        tree,
        arena,
        node: root,
        key: None,
        child: None,
        child_proof: None,
        provisional: None,
        shaping: &[],
        inline_cache: None,
    }
}

#[test]
fn second_axis_refusal_preserves_first_extent() {
    use GridLine::*;
    let mut tree = SimpleTree::default();
    let root = tree.insert(
        None,
        BoxStyle {
            display: Display::Grid,
            ..Default::default()
        },
    );
    let mut style = BoxStyle::default();
    style.grid_item.placement = [[Line(2), Auto], [Line(3), Auto]];
    tree.insert(Some(root), style);
    let arena = FragmentArena::default();
    let ctx = context(&tree, root, &arena);
    let mut r = old::Placement::new(
        [1, 1],
        Default::default(),
        BoxChildren::new(root),
        1,
        Some(2),
    )
    .unwrap();
    let mut k = Placement::new(
        [1, 1],
        Default::default(),
        BoxChildren::new(root),
        1,
        Some(2),
    )
    .unwrap();
    for _ in 0..8 {
        let a = r.step(&ctx);
        assert_eq!(a, k.step(&ctx));
        if let Err(reason) = a {
            assert_eq!(reason, LayoutRefusal::GridTrackLimit { maximum: 2 });
            assert_eq!(r.end, [2, 1]);
            assert_eq!(r.end, k.end);
            r.retire(&arena);
            k.retire(&arena);
            assert!(arena.release_queue().is_empty());
            return;
        }
    }
    panic!("missing refusal")
}

#[test]
fn sparse_read_at_the_last_paid_cell() {
    use laser_grid as k;
    let s = k::GridState {
        right: 130,
        bottom: 1,
        maximum: 4096,
        ..Default::default()
    };
    let mut w = k::GridWalk {
        sx: 1,
        x: 1,
        width: 65,
        height: 1,
        ..Default::default()
    };
    let prior = k::GridWord::default();
    let read = k::grid_probe(&mut w, &s, &[1], &prior).unwrap();
    assert_eq!(
        (read.action, read.row, read.block, w.x, w.paid),
        (8, 0, 1, 64, 63)
    );
    let collision = k::GridWord { mask: 1, ..read };
    let stop = k::grid_probe(&mut w, &s, &[1], &collision).unwrap();
    assert_eq!((stop.action, w.sx, w.x, w.paid), (5, 2, 2, 64));
    w.paid = 0;
    let more = k::grid_probe(&mut w, &s, &[1], &prior).unwrap();
    assert_eq!((more.action, w.x, w.paid), (8, 64, 62));
}

#[test]
fn retire_each_prefix_of_a_cross_word_placement() {
    use GridLine::*;
    // 61 separate overflow rows, two overflow words on row zero,
    // and a row lock leave exactly 64 map entries for cleanup.
    let mut tree = SimpleTree::default();
    let root = tree.insert(
        None,
        BoxStyle {
            display: Display::Grid,
            ..Default::default()
        },
    );
    for placement in [
        [[Line(65), Auto], [Line(1), Auto]],
        [[Line(65), Auto], [Line(3), Span(61)]],
        [[Auto, Auto], [Line(1), Auto]],
        [[Auto, Span(65)], [Line(1), Auto]],
    ] {
        let mut style = BoxStyle::default();
        style.grid_item.placement = placement;
        tree.insert(Some(root), style);
    }
    let mut peak = 0;
    for stop in 0..512 {
        let a = FragmentArena::default();
        let b = FragmentArena::default();
        let (xa, xb) = (context(&tree, root, &a), context(&tree, root, &b));
        let mut r = old::Placement::new(
            [130, 63],
            Default::default(),
            BoxChildren::new(root),
            4,
            None,
        )
        .unwrap();
        let mut k = Placement::new(
            [130, 63],
            Default::default(),
            BoxChildren::new(root),
            4,
            None,
        )
        .unwrap();
        let mut done = false;
        for _ in 0..stop {
            let x = r.step(&xa).unwrap();
            let y = k.step(&xb).unwrap();
            assert_eq!(x, y);
            if x {
                assert_eq!(r.items[3].range(0, 0), 65..130);
                assert_eq!(k.items[3].range(0, 0), 65..130);
                done = true;
                break;
            }
        }
        r.retire(&a);
        k.retire(&b);
        drop((r, k));
        let count = |arena: &FragmentArena| {
            let mut q = arena.release_queue();
            let n = q.drain(512);
            assert!(q.is_empty());
            n
        };
        let (x, y) = (count(&a), count(&b));
        assert_eq!(x, y, "prefix {stop}");
        peak = peak.max(y);
        if done {
            assert!(peak >= 63);
            return;
        }
    }
    panic!("placement did not settle");
}

#[test]
fn area_holes_overlap_and_named_rectangles() {
    for rows in [
        &["a a a", "a . a", "a a a"][..],
        &["a b a"][..],
        &["a . a"][..],
        &["a a", "a ."][..],
        &["a b", "b a"][..],
        &["a a b", "a c b"][..],
        &["a a b", "a a b", "c c ."][..],
        &["a a .", "b c .."][..],
    ] {
        let a = old_names::GridLineNames::from_areas(rows);
        let b = GridLineNames::from_areas(rows);
        assert_eq!(a.as_ref().err(), b.as_ref().err());
        if let (Ok(a), Ok(b)) = (a, b) {
            for i in 0..2 {
                for name in ["a", "b", "c", "missing"] {
                    for end in [true, false] {
                        assert_eq!(a[i].resolve_edge(name, end), b[i].resolve_edge(name, end));
                    }
                }
            }
        }
    }
}

#[test]
fn extreme_counting_breadths() {
    let kind = QuestionKind::Layout(Default::default());
    let calc = CalcTable::default();
    for v in [
        f32::MAX,
        f32::MIN,
        0.,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
    ] {
        let mut style = BoxStyle::default();
        style.size[0] = LengthValue::Px(128.);
        let track = GridTrackSize::Length(LengthValue::Px(v));
        style.grid.columns.push(track.clone());
        style.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
            at: 0,
            tracks: vec![track],
            fit: false,
        });
        assert_eq!(
            old_repeat::auto_repeat_count(&style, 0, &kind, &calc),
            auto_repeat_count(&style, 0, &kind, &calc)
        );
    }
}

#[test]
fn negative_first_survives_a_later_span_refusal() {
    use GridLine::*;
    let mut tree = SimpleTree::default();
    let root = tree.insert(
        None,
        BoxStyle {
            display: Display::Grid,
            ..Default::default()
        },
    );
    let mut style = BoxStyle::default();
    style.grid_item.placement = [[Line(-9), Auto], [Auto, Span(5000)]];
    tree.insert(Some(root), style);
    let arena = FragmentArena::default();
    let ctx = context(&tree, root, &arena);
    let mut r =
        old::Placement::new([2, 1], Default::default(), BoxChildren::new(root), 1, None).unwrap();
    let mut k =
        Placement::new([2, 1], Default::default(), BoxChildren::new(root), 1, None).unwrap();
    for _ in 0..8 {
        let a = r.step(&ctx);
        assert_eq!(a, k.step(&ctx));
        assert_eq!(r.first, k.first);
        if let Err(reason) = a {
            assert_eq!(reason, LayoutRefusal::GridTrackLimit { maximum: 4096 });
            assert_eq!(k.first, [-6, 0]);
            return;
        }
    }
    panic!("missing refusal")
}

#[test]
fn malformed_templates_limit_and_zero_track_repeats() {
    for text in [
        "repeat(3,)",
        "repeat(3, [x])",
        "a ]",
        "[x]",
        "]",
        " )",
        " )(",
        "a ]x[",
    ] {
        assert_eq!(
            old_names::GridLineNames::split_repeated_template(text, 1).unwrap_err(),
            "grid-line"
        );
        assert_eq!(
            GridLineNames::split_repeated_template(text, 1).unwrap_err(),
            "grid-line"
        );
    }
    let calc = CalcTable::default();
    let kind = QuestionKind::Layout(Default::default());
    for n in [4095, 4096, 4097] {
        let t = format!("{}repeat(auto-fill, 3px)", "2px ".repeat(n));
        let a = old_names::GridLineNames::split_repeated_template(&t, 1);
        let b = GridLineNames::split_repeated_template(&t, 1);
        assert_eq!(a.map(|(s, _)| s), b.map(|(s, _)| s));
        for size in [0, 1] {
            let mut style = BoxStyle::default();
            style.grid.columns = vec![GridTrackSize::Auto; n];
            style.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
                at: 0,
                tracks: vec![GridTrackSize::Auto; size],
                fit: false,
            });
            assert_eq!(
                old_repeat::auto_repeat_count(&style, 0, &kind, &calc),
                auto_repeat_count(&style, 0, &kind, &calc)
            );
        }
    }
}

#[test]
fn malformed_cursor_and_parse_result_are_rejected() {
    use laser_grid as k;
    let state = k::GridState {
        maximum: 4096,
        ..Default::default()
    };
    for (width, height) in [(0, 1), (1, -1), (-2, 4), (1, 0)] {
        let mut w = k::GridWalk {
            width,
            height,
            ..Default::default()
        };
        assert_eq!(
            k::grid_probe(&mut w, &state, &[], &Default::default())
                .unwrap()
                .action,
            3
        );
        assert_eq!(k::grid_mark(&mut w, 0, 0, 4096).unwrap().action, 3);
        assert_eq!(w.paid, 0);
    }
    for count in [i64::MAX, i64::MIN, 1 << 32, 0] {
        let edge = k::GridRaw {
            kind: 7,
            slot: 1,
            count,
        };
        let pair = k::grid_pair(edge, Default::default(), &[1], &[], 0, 0, 1, true).unwrap();
        assert_eq!((pair.left, pair.right), (5, 5));
    }
}
