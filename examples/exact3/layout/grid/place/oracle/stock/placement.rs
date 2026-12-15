pub(crate) fn print_case(kind: &str, v: Vec<i64>) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var("GD_TRACE").unwrap())
        .unwrap();
    let line = format!(
        "{} {}\n",
        kind,
        v.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
    file.write_all(line.as_bytes()).unwrap();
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

pub(crate) fn trace(
    ctx: &StepContext<'_>,
    explicit: [usize; 2],
    flow: GridAutoFlow,
    limit: Option<u32>,
    coverage: u8,
    children: BoxChildren,
) {
    let tree = ctx.tree;
    use GridLine::*;
    let mut mirror = children.restarted(ctx.node);
    let result = Placement::new(explicit, flow, children, 0, limit);
    let mut v = vec![
        explicit[0] as i64,
        explicit[1] as i64,
        limit.map(i64::from).unwrap_or(-1),
        flow.axis as i64,
        flow.packing as i64,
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
            assert!(v[7] < 200000);
            v[7] += 1;
            if matches!(p.phase, Phase::Gather(_)) {
                match mirror.step(tree) {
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
            let status = match p.step(ctx) {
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
                assert!(p.step(ctx).unwrap());
            }
            p.retire(&FragmentArena::default());
            break;
        }
    } else if let Err(err) = result {
        refusal(err);
    }
    print_case("phase", v);
}
impl Placement {
    pub(crate) fn observe_edges(&self, axis: usize, lines: [GridLine; 2]) {
        let [l, r] = self.positioned_lines(axis, lines);
        let explicit = self.explicit[axis];
        let (start, span) = placement(lines, explicit);
        let mut v = vec![explicit, self.first[axis], self.end[axis]];
        pair(&mut v, lines);
        v.extend([
            l.is_some() as i64 + 2 * r.is_some() as i64,
            l.unwrap_or_default(),
            r.unwrap_or_default(),
            start.is_some() as i64,
            start.unwrap_or_default(),
            span,
        ]);
        print_case("line", v);
    }
}
