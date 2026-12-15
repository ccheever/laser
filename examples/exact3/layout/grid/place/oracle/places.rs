pub(crate) fn print_case(name: &str, v: Vec<i64>) {
    println!(
        "{name} {}",
        v.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
}

fn pair(fields: &mut Vec<i64>, lines: [GridLine; 2]) {
    for l in lines {
        fields.extend(match l {
            GridLine::Auto => [0, 0],
            GridLine::Line(x) => [1, x as i64],
            GridLine::Span(n) => [2, n as i64],
        });
    }
}

fn scenario(
    explicit: [usize; 2],
    flow: GridAutoFlow,
    limit: Option<u32>,
    mask: u8,
    children: &[BoxStyle],
    cancel: usize,
) {
    let mut tree = SimpleTree::default();
    let root = tree.insert(None, BoxStyle::default());
    for c in children {
        tree.insert(Some(root), c.clone());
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
    trace(
        &ctx,
        explicit,
        flow,
        limit,
        mask,
        BoxChildren::new(root),
        cancel,
    );
}

pub(crate) fn trace(
    ctx: &StepContext<'_>,
    explicit: [usize; 2],
    flow: GridAutoFlow,
    limit: Option<u32>,
    mask: u8,
    children: BoxChildren,
    cancel: usize,
) {
    let tree = ctx.tree;
    let mut walk = children.restarted(ctx.node);
    let mut v = vec![
        explicit[0] as i64,
        explicit[1] as i64,
        flow.axis as i64,
        flow.packing as i64,
        limit.is_some() as i64,
        limit.unwrap_or_default() as i64,
        mask as i64,
    ];
    let mut p = match Placement::new(
        explicit,
        flow,
        children,
        tree.children(ctx.node).len(),
        limit,
    ) {
        Ok(p) => p,
        Err(LayoutRefusal::GridTrackLimit { maximum }) => {
            v.extend([2, maximum as i64]);
            print_case("place", v);
            return;
        }
        _ => panic!(),
    };
    p.coverage = core::array::from_fn(|i| (mask & (1 << i) != 0).then(BTreeMap::new));
    v.extend([0, p.max_tracks as i64, 0]);
    let mut n = 0;
    let mut credit = Budget::new(1);
    let mut retries = 0;
    while n < cancel {
        assert!(n < 200000);
        if !credit.charge(1) {
            credit = Budget::new(1);
            assert!(credit.charge(1));
        }
        n += 1;
        if let Phase::Gather(_) = p.phase {
            match walk.step(tree) {
                Some(Some(key)) => {
                    let c = tree.style(key);
                    v.extend([
                        2,
                        key.index as i64,
                        key.generation as i64,
                        c.position as i64,
                        c.order as i64,
                    ]);
                    for l in c.grid_item.placement {
                        pair(&mut v, l);
                    }
                }
                Some(None) => v.push(0),
                None => v.push(1),
            }
        }
        let status = match p.step(ctx) {
            Ok(false) => 0,
            Ok(true) => 1,
            Err(LayoutRefusal::GridTrackLimit { maximum }) => {
                assert_eq!(maximum, p.max_tracks);
                2
            }
            _ => panic!(),
        };
        let phase = match p.phase {
            Phase::Gather(_) => 0,
            Phase::Sort => 1,
            Phase::Start => 2,
            Phase::Probe(_) => 3,
            Phase::Mark(_) => 4,
            Phase::Placed => 5,
            Phase::LockRows(_) => 6,
            Phase::ClearOccupancy => 7,
            Phase::Done => 8,
        };
        v.extend([
            status,
            phase,
            credit.remaining as i64,
            credit.spent as i64,
            p.first[0],
            p.first[1],
            p.end[0],
            p.end[1],
            p.items.len() as i64,
            p.out_of_flow.len() as i64,
            p.group as i64,
            p.ordered.len() as i64,
            p.occupied.wide.len() as i64,
            p.locked_cursor.len() as i64,
            p.dense_cursor.len() as i64,
        ]);
        match p.phase {
            Phase::Gather(i) => v.push(i as i64),
            Phase::Probe(c) | Phase::Mark(c) => {
                v.extend([c.start[0], c.start[1], c.cell[0], c.cell[1]])
            }
            Phase::LockRows(y) => v.push(y),
            _ => {}
        }
        if status != 0 {
            retries += 1;
            if retries == 2 {
                break;
            }
        }
    }
    v[9] = n as i64;
    for item in &p.items {
        v.extend([item.node.index as i64, item.node.generation as i64]);
        for axis in 0..2 {
            v.extend([
                item.definite[axis].is_some() as i64,
                item.definite[axis].unwrap_or_default(),
                item.start[axis],
                item.span[axis],
            ]);
            if matches!(p.phase, Phase::Done) {
                let r = item.range(axis, p.first[axis]);
                v.extend([r.start as i64, r.end as i64]);
            }
        }
    }
    for key in &p.out_of_flow {
        v.extend([key.index as i64, key.generation as i64]);
    }
    for cov in &p.coverage {
        v.push(cov.as_ref().map_or(0, BTreeMap::len) as i64);
        if let Some(map) = cov {
            for (&line, &delta) in map {
                v.extend([line, delta]);
            }
        }
    }
    p.retire(&FragmentArena::default());
    assert!(p.coverage.iter().all(Option::is_none));
    print_case("place", v);
}

pub fn cases() {
    use GridLine::*;
    let mut p = Placement::new(
        [2000, 1],
        Default::default(),
        BoxChildren::new(NodeKey::default()),
        1,
        None,
    )
    .unwrap();
    for x in 0..2000 {
        p.occupied.set([x, 0]);
    }
    p.group = 2;
    let item = Item {
        node: NodeKey::default(),
        definite: [None; 2],
        start: [0, 0],
        span: [1, 1],
    };
    let mut candidate = Candidate::new([0, 0]);
    let mut batches = vec![2000];
    for _ in 0..16 {
        let Phase::Probe(next) = p.probe(candidate, item).unwrap() else {
            panic!()
        };
        batches.extend(next.start);
        candidate = next;
    }
    print_case("probe", batches);
    let make = |x, y, w, h, order| {
        let mut s = BoxStyle {
            order,
            ..Default::default()
        };
        s.grid_item.placement = [[x, Span(w)], [y, Span(h)]];
        s
    };
    let auto = BoxStyle::default();
    let df = GridAutoFlow::default();
    let all = usize::MAX;
    scenario(
        [3, 3],
        df,
        None,
        0,
        &[
            auto.clone(),
            make(Line(1), Line(1), 2, 1, 0),
            make(Auto, Line(1), 1, 1, 0),
            make(Line(3), Auto, 1, 1, 0),
        ],
        all,
    );
    for column in [false, true] {
        for dense in [false, true] {
            let flow = GridAutoFlow {
                axis: if column {
                    GridFlowAxis::Column
                } else {
                    GridFlowAxis::Row
                },
                packing: if dense {
                    GridPacking::Dense
                } else {
                    GridPacking::Sparse
                },
            };
            let (w, h) = if column { (1, 2) } else { (2, 1) };
            let two = make(Auto, Auto, w, h, 0);
            scenario(
                [3, 3],
                flow,
                None,
                3,
                &[two.clone(), two, auto.clone()],
                all,
            );
            let mut cases = vec![
                make(Line(-6), Line(-5), 2, 1, 1),
                make(Auto, Line(1), 1, 2, -1),
                make(Line(2), Auto, 2, 1, -1),
                make(Auto, Auto, 2, 1, 0),
                auto.clone(),
                make(Line(1), Auto, 1, 2, 2),
                make(Auto, Line(1), 2, 2, -4),
                make(Auto, Auto, 2, 1, 0),
                make(Auto, Line(2), 1, 1, 2),
                make(Line(2), Auto, 2, 1, 1),
            ];
            cases.extend(
                [Position::Absolute, Position::Fixed, Position::Sticky].map(|position| BoxStyle {
                    position,
                    ..Default::default()
                }),
            );
            cases.push(BoxStyle {
                display: Display::None,
                ..Default::default()
            });
            scenario([3, 3], flow, Some(40), 3, &cases, all);
        }
    }
    for line in [Line(i32::MIN + 1), Line(i32::MAX), Line(4097)] {
        scenario([0, 0], df, None, 0, &[make(line, Line(1), 1, 1, 0)], all);
    }
    for bad in [
        make(Auto, Line(1), u32::MAX, 1, 0),
        make(Line(2), Line(3), 1, 1, 0),
        make(Line(-3), Auto, 1, 3, 0),
    ] {
        scenario([1, 1], df, Some(2), 3, &[bad], all);
    }
    for size in [[4097, 0], [0, 4097], [4096, 4096], [0, 0]] {
        scenario(size, df, None, 0, &[], all);
    }
    scenario([1, 1], df, Some(1), 3, &[auto.clone(), auto.clone()], all);
    scenario([0, 0], df, Some(0), 0, &[auto.clone()], all);
    scenario(
        [0, 0],
        df,
        Some(4097),
        0,
        &[make(Line(4097), Line(1), 1, 1, 0)],
        all,
    );
    for width in [63, 64, 65, 129] {
        let wide = make(Line(1), Line(1), width, 2, 0);
        scenario(
            [135, 1],
            df,
            None,
            1,
            &[wide, auto.clone(), make(Auto, Auto, width, 1, 0)],
            all,
        );
    }
    // A wide word on each of 64 rows requires a further cleanup charge.
    scenario(
        [66, 64],
        df,
        None,
        2,
        &[make(Line(65), Line(1), 1, 64, 0), auto.clone()],
        all,
    );
    let prefix = [
        make(Line(64), Line(1), 70, 1, 4),
        make(Auto, Line(1), 1, 2, -2),
        auto.clone(),
    ];
    for cancel in [0, 2, 4, 6, 9, 12, 16, 19, 21] {
        scenario([140, 2], df, None, 3, &prefix, cancel);
    }
    let mut seed = 0x9a1128u32;
    let mut r = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for i in 0..24 {
        let mut line = || match r() % 5 {
            0 | 1 => Line((r() % 13) as i32 - 6),
            2 => Span(r() % 4),
            _ => Auto,
        };
        let mut list = Vec::new();
        for j in 0..7 {
            let mut s = BoxStyle {
                order: (j * i) % 5 - 2,
                ..Default::default()
            };
            s.grid_item.placement = [[line(), line()], [line(), line()]];
            list.push(s);
        }
        let flow = GridAutoFlow {
            axis: if i % 2 == 1 {
                GridFlowAxis::Column
            } else {
                GridFlowAxis::Row
            },
            packing: if i % 4 >= 2 {
                GridPacking::Dense
            } else {
                GridPacking::Sparse
            },
        };
        scenario([5, 4], flow, Some(15), i as u8 % 4, &list, all);
    }
}
