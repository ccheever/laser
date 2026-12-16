// Drive the unmodified step function. A second walk records the API replies
// to Gather without looking inside BoxChildren or editing the reference.
pub fn phases() {
    use GridLine::*;
    let mut seed = 0x98ad02u32;
    let mut random = |n: u32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % n
    };
    for id in 0..69 {
        let mut tree = SimpleTree::default();
        let node = tree.insert(
            None,
            BoxStyle {
                display: Display::Grid,
                ..Default::default()
            },
        );
        let mut flow = GridAutoFlow::default();
        if id & 1 != 0 {
            flow.axis = GridFlowAxis::Column;
        }
        if id & 2 != 0 {
            flow.packing = GridPacking::Dense;
        }
        let explicit = match id {
            0 => [0, 0],
            1 => [4097, 0],
            2 => [2, 3],
            3 => [0, 0],
            4..=7 => [140, 140],
            66..=67 => [256, 256],
            _ => [7, 6],
        };
        let limit = match id {
            2 => Some(2),
            3 => Some(0),
            8..=11 | 64..=65 => Some(7),
            12..=15 => Some(9),
            _ => None,
        };
        let count = match id {
            0 => 0,
            4..=7 => 3,
            16..=19 => 72,
            64..=65 => 1,
            66..=67 => 3,
            68 => 64,
            _ => 13,
        };
        let coverage = (id / 4) & 3;
        for i in 0..count {
            let mut style = BoxStyle::default();
            let mut axes = [[Auto; 2]; 2];
            if id == 68 {
                axes[1] = [Line(i + 1), Auto];
            } else if id >= 66 {
                axes[id & 1] = [Span(64), Auto];
            } else if id >= 64 {
                axes = [[Line(1), Span(7)], [Line(1), Span(7)]];
            } else if (4..=7).contains(&id) {
                if i == 0 {
                    axes = [[Line(1), Span(67)], [Line(1), Span(2)]];
                }
                if i == 1 {
                    axes = [[Span(65), Auto], [Span(2), Auto]];
                }
            } else if (16..=19).contains(&id) {
                axes[(id & 1) ^ 1] = [Line(i + 1), Span(2)];
            } else if (20..=23).contains(&id) {
                axes = [[Line(i + 1), Span(3)], [Line(-2), Line(1)]];
            } else {
                if id % 5 != 0 {
                    style.order = match i {
                        0 => i32::MAX,
                        1 => i32::MIN,
                        _ => random(7) as i32 - 3,
                    };
                }
                if i == 4 {
                    style.position = Position::Absolute;
                }
                if i == 6 {
                    style.position = Position::Fixed;
                }
                if i == 8 {
                    style.display = Display::None;
                }
                for axis in &mut axes {
                    let span = Span(random(4));
                    *axis = match random(6) {
                        0 => [Line(random(8) as i32 - 1), span],
                        1 => [span, Line(-1)],
                        2 => [Line(-9), Line(-6)],
                        3 => [span, Auto],
                        _ => [Auto, Auto],
                    };
                }
                if id == 8 {
                    axes[1] = [Span(8), Auto];
                }
                if id == 9 {
                    axes = [[Line(0), Auto], [Span(8), Auto]];
                }
                if (24..=27).contains(&id) {
                    axes = [[Span(2), Auto], [Span(3), Auto]];
                }
            }
            style.grid_item.placement = axes;
            tree.insert(Some(node), style);
        }
        record(
            tree,
            node,
            explicit,
            flow,
            limit,
            coverage,
            BoxChildren::measured(node),
        );
    }

    // ClearOccupancy needs a final empty visit after the last pop.
    // Exercise both sides of 64 and 128 visits with sparse row locks.
    for rows in [62, 63, 64, 126, 127, 128] {
        cleanup(rows, false);
    }
    for rows in [62, 63, 64] {
        cleanup(rows, true);
    }

    // The automatic minor span alone expands an empty grid at group 2.
    for column in [false, true] {
        for span in [6, 7, 8] {
            let mut tree = SimpleTree::default();
            let node = tree.insert(None, BoxStyle::default());
            let mut style = BoxStyle::default();
            style.grid_item.placement[column as usize] = [Span(span), Auto];
            tree.insert(Some(node), style);
            let mut flow = GridAutoFlow::default();
            if column {
                flow.axis = GridFlowAxis::Column;
            }
            record(
                tree,
                node,
                [0, 0],
                flow,
                Some(7),
                0,
                BoxChildren::measured(node),
            );
        }
    }
}

fn cleanup(rows: i32, wide: bool) {
    use GridLine::*;
    let mut tree = SimpleTree::default();
    let node = tree.insert(None, BoxStyle::default());
    for i in 0..rows {
        let mut style = BoxStyle::default();
        style.grid_item.placement = [
            [if wide { Line(66) } else { Auto }, Auto],
            [Line(i + 1), Auto],
        ];
        tree.insert(Some(node), style);
    }
    if wide {
        // Keep probing active so the definite cells populate the wide store.
        tree.insert(Some(node), BoxStyle::default());
    }
    record(
        tree,
        node,
        [1, 0],
        GridAutoFlow::default(),
        None,
        0,
        BoxChildren::new(node),
    );
}

fn record(
    tree: SimpleTree,
    node: NodeKey,
    explicit: [usize; 2],
    flow: GridAutoFlow,
    limit: Option<u32>,
    coverage: usize,
    children: BoxChildren,
) {
    use GridLine::*;
    let arena = FragmentArena::default();
    let ctx = StepContext {
        prior: None,
        tree: &tree,
        arena: &arena,
        node,
        key: None,
        child: None,
        child_proof: None,
        provisional: None,
        shaping: &[],
        inline_cache: None,
    };
    let mut mirror = children.restarted(node);
    let result = Placement::new(explicit, flow, children, 0, limit);
    let mut v = vec![
        explicit[0] as i64,
        explicit[1] as i64,
        limit.map(i64::from).unwrap_or(-1),
        (flow.axis == GridFlowAxis::Column) as i64,
        (flow.packing == GridPacking::Dense) as i64,
        coverage as i64,
        result.is_err() as i64,
        0,
    ];
    let refusal = |err| match err {
        LayoutRefusal::GridTrackLimit { maximum } => {
            assert_eq!(maximum, limit.unwrap_or(4096) as usize)
        }
        _ => unreachable!(),
    };
    if let Ok(mut p) = result {
        p.coverage = core::array::from_fn(|a| (coverage & (1 << a) != 0).then(BTreeMap::new));
        loop {
            assert!(v[7] < 5000);
            v[7] += 1;
            if matches!(p.phase, Phase::Gather(_)) {
                match mirror.step(&tree) {
                    Some(None) => v.push(0),
                    None => v.push(1),
                    Some(Some(n)) => {
                        let s = tree.style(n);
                        v.extend([
                            2,
                            n.index as i64,
                            n.generation as i64,
                            s.order as i64,
                            match s.position {
                                Position::Absolute => 1,
                                Position::Fixed => 2,
                                _ => 0,
                            },
                        ]);
                        for line in s.grid_item.placement.into_iter().flatten() {
                            v.extend(match line {
                                Auto => [0, 0],
                                Line(x) => [1, x as i64],
                                Span(n) => [2, n as i64],
                            });
                        }
                    }
                }
            }
            let status = match p.step(&ctx) {
                Ok(done) => done as i64,
                Err(err) => {
                    refusal(err);
                    2
                }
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
                p.first[0],
                p.first[1],
                p.end[0],
                p.end[1],
                p.items.len() as i64,
                p.out_of_flow.len() as i64,
            ]);
            if status == 0 {
                continue;
            }
            if status == 1 {
                for t in &p.items {
                    v.extend([
                        t.node.index as i64,
                        t.node.generation as i64,
                        t.start[0],
                        t.start[1],
                        t.span[0],
                        t.span[1],
                        t.definite[0].is_some() as i64 + 2 * t.definite[1].is_some() as i64,
                    ]);
                }
                for n in &p.out_of_flow {
                    v.extend([n.index as i64, n.generation as i64]);
                }
                for axis in &p.coverage {
                    v.push(axis.as_ref().map_or(0, |m| m.len()) as i64);
                    if let Some(m) = axis {
                        for (&k, &delta) in m {
                            v.extend([k, delta]);
                        }
                    }
                }
                assert!(p.step(&ctx).unwrap());
            }
            p.retire(&arena);
            break;
        }
    } else if let Err(err) = result {
        refusal(err);
    }
    print!("phase");
    for x in v {
        print!(" {x}");
    }
    println!();
}
