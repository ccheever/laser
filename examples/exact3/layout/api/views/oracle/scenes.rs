use exact_layout::*;
use std::io::Write;
#[allow(dead_code)]
#[path = "adapter/wire.rs"]
mod wire;
use wire::*;

struct Fixture;
fn u(n: i32) -> U {
    U::from_raw(n)
}
fn box_rect(x: i32, y: i32, w: i32, h: i32) -> LayoutRect {
    LayoutRect {
        x: u(x),
        y: u(y),
        width: u(w),
        height: u(h),
    }
}
fn edges(t: i32, r: i32, b: i32, l: i32) -> LayoutSides {
    LayoutSides {
        top: u(t),
        right: u(r),
        bottom: u(b),
        left: u(l),
    }
}
fn insert(ctx: &StepContext<'_>, n: NodeKey, depth: u32, index: u32, kind: i32) -> FragmentId {
    let mut children = Vec::new();
    for (i, &node) in ctx.tree.children(n).iter().enumerate() {
        let indices: &[u32] = if i == 0 && depth == 0 && (kind == 6 || kind == 7) {
            &[1, 5, 0, 1]
        } else {
            &[0]
        };
        for (j, &idx) in indices.iter().enumerate() {
            let v = i as i32 * 17 + j as i32 * 8;
            let offset = if kind == 0 {
                LayoutPoint::default()
            } else {
                LayoutPoint {
                    x: u(v - 10),
                    y: u(27 - v),
                }
            };
            children.push(PlacedChild {
                fragment: insert(ctx, node, depth + 1, idx, kind),
                offset,
            });
        }
    }
    let mut f = Fragment {
        node: n,
        index,
        key: (ctx.key.unwrap().0, ctx.tree.epoch(n)),
        children: children.into_iter().collect(),
        ..Default::default()
    };
    if kind != 0 {
        f.size = LayoutSize {
            width: u(107 - depth as i32 * 17),
            height: u(128 - depth as i32 * 24),
        };
        f.padding = edges(2, 3, 7, 9);
        f.border = edges(1, 2, 3, 4);
        if (depth == 0 && kind == 2) || (depth == 1 && kind == 4) {
            f.scroll = Some(Box::new(ScrollGeometry {
                port: box_rect(7, 12, 80, 73),
                overflow: box_rect(-5, -17, 700, 460),
            }));
        }
        if kind == 11 && depth == 1 {
            f.key.1 = Epoch(f.key.1 .0 + 1);
        }
        if kind == 16 && depth == 1 {
            f.node.generation += 1;
        }
    }
    ctx.arena.insert(f)
}
impl SolverFrame for Fixture {
    fn step(&mut self, ctx: &mut StepContext<'_>, _: &mut Budget) -> FrameStep {
        FrameStep::Finish(FrameAnswer::Layout(insert(
            ctx,
            ctx.node,
            0,
            0,
            ctx.tree.style(ctx.node).order,
        )))
    }
}
fn refusal(e: LayoutRefusal) -> (u32, u32) {
    use LayoutRefusal::*;
    match e {
        UnsupportedSpace => (10, 0),
        UnlinkedSolver("paint-inline-or-float") => (11, 0),
        UnlinkedSolver("paint-anonymous-fragment") => (12, 0),
        UnlinkedSolver("sticky-table") => (13, 0),
        UnlinkedSolver("sticky-nested-or-inline") => (14, 0),
        UnlinkedSolver("sticky-columns") => (15, 0),
        InvalidLength(d) => (16, d as u32),
        _ => panic!("{e:?}"),
    }
}
fn emit(kind: u32, answer: Result<Vec<u32>, LayoutRefusal>, callbacks: Vec<u32>) {
    let (status, detail, result) = match answer {
        Ok(v) => (0, 0, v),
        Err(e) => {
            let (s, d) = refusal(e);
            (s, d, vec![])
        }
    };
    let mut stdout = std::io::stdout().lock();
    for word in [
        kind,
        status,
        detail,
        result.len() as u32,
        callbacks.len() as u32,
    ]
    .into_iter()
    .chain(result)
    .chain(callbacks)
    {
        stdout.write_all(&word.to_le_bytes()).unwrap();
    }
}
fn project(job: &LayoutSession, kind: i32, seed: u32) {
    let mut callbacks = vec![];
    let result = job.paint_order(|n| {
        callbacks.extend([n.index, n.generation]);
        if kind == 0 {
            return PaintStyle::default();
        }
        let v = n.index.wrapping_mul(2654435761).wrapping_add(seed);
        PaintStyle {
            z_index: [
                None,
                Some(0),
                Some(-2),
                Some(9),
                None,
                Some(i32::MIN),
                Some(i32::MAX),
            ][(v % 7) as usize],
            isolates: v % 5 == 1,
        }
    });
    emit(
        0,
        result.map(|rows| {
            let mut d = vec![];
            for r in rows {
                d.extend([r.node.index, r.node.generation, r.index]);
                d.extend(rect(r.bounds));
                d.extend(rect(r.visible_bounds));
            }
            d
        }),
        callbacks,
    );
    if kind == 16 {
        return;
    }
    let (viewport, origin) = if kind == 0 {
        Default::default()
    } else {
        (
            LayoutSize {
                width: u(128),
                height: u(241),
            },
            LayoutPoint { x: u(-6), y: u(22) },
        )
    };
    let result = job.sticky_constraints(viewport, origin);
    emit(
        1,
        result.map(|rows| {
            let mut d = vec![];
            let mut rows: Vec<_> = rows.into_iter().collect();
            rows.sort_by_key(|r| r.0);
            for (node, r) in rows {
                let sc = r.scroller.unwrap_or_default();
                d.extend([
                    node.index,
                    node.generation,
                    r.root.index,
                    r.root.generation,
                    r.epoch.0 as u32,
                    (r.epoch.0 >> 32) as u32,
                    r.scroller.is_some() as u32,
                    sc.index,
                    sc.generation,
                ]);
                for edges in [r.natural, r.limits, r.port] {
                    d.extend(edges.map(raw));
                }
                for v in r.insets {
                    d.extend([v.is_some() as u32, raw(v.unwrap_or_default())]);
                }
                d.extend([r.writing.mode as u32, r.writing.direction as u32]);
            }
            d
        }),
        vec![],
    );
}
fn scene(n: usize, display: Display, kind: i32, seed: u32) {
    let mut tree = SimpleTree::default();
    let mut root_style = BoxStyle {
        display,
        order: kind,
        ..Default::default()
    };
    if kind != 0 {
        root_style.writing = Writing {
            mode: if seed & 1 == 0 {
                WritingMode::VerticalRl
            } else {
                WritingMode::HorizontalTb
            },
            direction: Direction::Rtl,
        };
        root_style.border = edges(2, 4, 5, 3);
        root_style.scrollbar_gutter = edges(-8, 7, 2, 5);
        root_style.overflow = if seed % 3 == 0 {
            [Overflow::Visible, Overflow::Clip]
        } else {
            [Overflow::Hidden, Overflow::Scroll]
        };
        if kind == 8 {
            root_style.column_style_mut().count = std::num::NonZeroU16::new(2);
        }
    }
    let root = tree.insert(None, root_style);
    for i in 0..n {
        let mut b = BoxStyle {
            display: Display::Block,
            position: Position::Sticky,
            ..Default::default()
        };
        if kind != 0 {
            b.inset = [
                LengthValue::Percent(0.25),
                LengthValue::Px(-1.0),
                LengthValue::Auto,
                LengthValue::Percent(0.5),
            ];
            b.margin = [
                LengthValue::Px(0.5),
                LengthValue::Auto,
                LengthValue::Px(-0.25),
                LengthValue::Percent(0.1),
            ];
            if kind == 7 || kind >= 20 {
                b.position = [
                    Position::Static,
                    Position::Relative,
                    Position::Absolute,
                    Position::Fixed,
                    Position::Sticky,
                ][(i + seed as usize) % 5];
                b.order = [2, -1, -1, 8, 1][i % 5];
                if i % 2 == 0 {
                    b.overflow = [Overflow::Clip, Overflow::Visible];
                }
            }
            if kind == 5 {
                b.display = Display::Inline;
            }
            if kind == 9 {
                b.display = Display::None;
            }
            if kind == 10 {
                b.float = FloatSide::Left;
            }
            if kind == 12 {
                b.inset[2] = LengthValue::Percent(f32::INFINITY);
            }
            if kind == 13 {
                b.margin[0] = LengthValue::Percent(f32::INFINITY);
            }
            if kind == 14 {
                b.display = Display::TableRow;
            }
            if kind == 15 {
                b.display = Display::TableCell;
            }
        }
        let child = tree.insert(Some(root), b);
        if kind == 17 {
            tree.set_text(child, "A".into());
        }
        if kind == 3 || kind == 4 || kind >= 20 {
            tree.insert(
                Some(child),
                BoxStyle {
                    display: Display::Block,
                    position: if kind >= 20 {
                        Position::Relative
                    } else {
                        Position::Sticky
                    },
                    ..Default::default()
                },
            );
        }
    }
    let mut registry = SolverRegistry::new(|_, _| Ok(Box::new(Fixture)));
    registry.columns = registry.block;
    let mut job = LayoutReleases::default().into_job(1, 1, tree, registry);
    if kind == 1 {
        project(&job, kind, seed);
    }
    let mut space = ConstraintSpace::default();
    if kind != 0 {
        space.percent_basis[0] = Some(u(1000));
    }
    job.start(root, space, Solver::Block)
        .unwrap_or_else(|e| panic!("kind {kind}: {e:?}"));
    let answer = job.step(&mut Budget::new(128));
    assert!(matches!(answer, Poll::Done(_)), "kind {kind} {answer:?}");
    project(&job, kind, seed);
    if kind == 0 && display == Display::Block && n == 1 {
        job.start(root, space, Solver::Block).unwrap();
        job.cancel();
        project(&job, kind, seed);
        let _ = job.write(move |tree| {
            tree.set_style(
                root,
                BoxStyle {
                    position: Position::Relative,
                    ..Default::default()
                },
            )
        });
        job.start(root, space, Solver::Block).unwrap();
        job.cancel();
        project(&job, kind, seed);
    }
}
fn main() {
    use Display::*;
    for row in std::io::stdin().lines() {
        let row: Vec<_> = row
            .unwrap()
            .split_whitespace()
            .map(|x| x.parse::<usize>().unwrap())
            .collect();
        if row[0] == 23 {
            let display = match row[2] {
                0 => Inline,
                2 => Block,
                5 => Flex,
                7 => Grid,
                11 => Table,
                _ => unreachable!(),
            };
            scene(row[1], display, 0, 0);
        }
    }
    for kind in 1..=17 {
        scene(2, Block, kind, kind as u32);
    }
    let mut seed = 0x5eed1234u32;
    for kind in 20..36 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        scene(
            5 + (seed % 7) as usize,
            [Block, Flex, Grid][kind as usize % 3],
            kind,
            seed,
        );
    }
}
