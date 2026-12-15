use crate::no_std_collections::HashMap;
use crate::wire::*;
use crate::*;
use alloc::rc::Rc;
use std::io::Write;

fn key(s: &[u32]) -> NodeKey {
    NodeKey {
        index: s[0],
        generation: s[1],
    }
}
fn error(code: u32, detail: u32) -> LayoutRefusal {
    use UnitDiagnostic::*;
    match code {
        10 => LayoutRefusal::UnsupportedSpace,
        11 => LayoutRefusal::UnlinkedSolver("paint-inline-or-float"),
        12 => LayoutRefusal::UnlinkedSolver("paint-anonymous-fragment"),
        13 => LayoutRefusal::UnlinkedSolver("sticky-table"),
        14 => LayoutRefusal::UnlinkedSolver("sticky-nested-or-inline"),
        15 => LayoutRefusal::UnlinkedSolver("sticky-columns"),
        16 => LayoutRefusal::InvalidLength(
            [
                NanInput,
                ZeroDenominator,
                Saturated,
                FactorClamped,
                NeedsIntrinsicSize,
            ][detail as usize],
        ),
        _ => panic!("invalid K action {code}"),
    }
}

pub fn offset(c: &StickyConstraint, p: LayoutPoint) -> LayoutPoint {
    let mut d = [0; 2];
    assert_eq!(
        views_k::la_views_offset(&offset_input(c, p), &mut d).unwrap(),
        2
    );
    LayoutPoint {
        x: unit(d[0]),
        y: unit(d[1]),
    }
}

pub fn project<T: LayoutTree>(
    job: &LayoutJob<T>,
    mut read: impl FnMut(FragmentId) -> Rc<Fragment>,
    mut paint: impl FnMut(NodeKey) -> PaintStyle,
    sticky: bool,
    viewport: LayoutSize,
    origin: LayoutPoint,
) -> Result<Vec<u32>, LayoutRefusal> {
    let root = job.accepted_root();
    let tree = job.tree();
    let mut s = vec![
        sticky as u32,
        root.is_some() as u32,
        root.unwrap_or_default().0,
        raw(viewport.width),
        raw(viewport.height),
        raw(origin.x),
        raw(origin.y),
    ];
    let mut action = 0;
    let mut a = vec![0; 308];
    let mut fragment = None;
    let capture = std::env::var("LA_REPLIES").ok();
    let mut tape = Vec::new();
    loop {
        if capture.is_some() {
            tape.extend([action, a[2], a[3], a[18], a[19], a[20], s.len() as u32]);
            tape.extend_from_slice(&s);
        }
        let next = loop {
            let result =
                views_k::la_views_step(&mut a, job.state.last_root_run_serial, action, &s).unwrap();
            if result != 17 {
                break result;
            }
            a.resize(a.len() * 2, 0);
        };
        action = next;
        if action == 0 || action >= 10 {
            if let Some(path) = capture {
                let mut file = std::fs::OpenOptions::new()
                    .append(true)
                    .create(true)
                    .open(path)
                    .unwrap();
                for word in [tape.len() as u32, a.len() as u32].into_iter().chain(tape) {
                    file.write_all(&word.to_le_bytes()).unwrap();
                }
            }
            return if action == 0 {
                Ok(a)
            } else {
                Err(error(action, a[2]))
            };
        }
        let node = key(&a[2..]);
        s.clear();
        match action {
            1 | 5 => {
                let f = read(FragmentId(a[2]));
                let live = tree.contains(f.node);
                let epoch = if live { tree.epoch(f.node).0 } else { 0 };
                s.extend([
                    f.node.index,
                    f.node.generation,
                    f.key.1 .0 as u32,
                    (f.key.1 .0 >> 32) as u32,
                    live as u32,
                    epoch as u32,
                    (epoch >> 32) as u32,
                ]);
                if live {
                    let b = tree.style(f.node);
                    if action == 5 {
                        s.extend([b.writing.mode as u32, b.writing.direction as u32]);
                    } else {
                        s.extend([raw(f.size.width), raw(f.size.height), f.index]);
                        s.extend_from_slice(&styled(0, b, &[])[1..14]);
                        for c in f.children.iter() {
                            s.extend([c.fragment.0, raw(c.offset.x), raw(c.offset.y)]);
                        }
                    }
                }
            }
            2 => {
                let n = read(FragmentId(a[2])).node;
                s.extend([n.index, n.generation]);
            }
            3 => {
                let b = tree.style(node);
                s.extend([
                    b.display as u32,
                    b.float as u32,
                    (!tree.text(node).is_empty()) as u32,
                    b.position as u32,
                ]);
            }
            4 => {
                let p = paint(node);
                s.extend([
                    p.z_index.is_some() as u32,
                    p.z_index.unwrap_or_default() as u32,
                    p.isolates as u32,
                ]);
                for &child in tree.children(node) {
                    s.extend([child.index, child.generation]);
                    if a[18] != 0 {
                        let b = tree.style(child);
                        s.extend([b.position as u32, b.order as u32]);
                    } else {
                        s.extend([0, 0]);
                    }
                }
            }
            6 => {
                let f = read(FragmentId(a[2]));
                let b = tree.style(f.node);
                s.extend([
                    f.node.index,
                    f.node.generation,
                    raw(f.size.width),
                    raw(f.size.height),
                    b.display as u32,
                    b.position as u32,
                    b.writing.mode as u32,
                    b.writing.direction as u32,
                    b.establishes_columns() as u32,
                ]);
                s.extend(sides(f.padding));
                s.extend(sides(f.border));
                s.push(f.scroll.is_some() as u32);
                let g = f.scroll.as_deref().copied().unwrap_or_default();
                s.extend(rect(g.port));
                s.extend(rect(g.overflow));
                s.push(f.key.0 .0);
                fragment = Some(f);
            }
            7 | 8 => {
                let b = tree.style(node);
                let (values, bases) = if action == 7 {
                    (b.inset, [a[18], a[19], a[18], a[19]].map(|x| Some(unit(x))))
                } else {
                    (
                        b.margin,
                        [job.arena().space(SpaceId(a[20])).percent_basis[0]; 4],
                    )
                };
                match resolve_lengths(values, bases, tree.calc_table()) {
                    Ok(values) => {
                        s.push(0);
                        for v in values {
                            s.extend([v.is_some() as u32, raw(v.unwrap_or_default())]);
                        }
                    }
                    Err(e) => s.push(e as u32 + 1),
                }
            }
            9 => {
                for c in fragment.take().unwrap().children.iter() {
                    s.extend([
                        job.published_child(c.fragment).0,
                        raw(c.offset.x),
                        raw(c.offset.y),
                    ]);
                }
            }
            _ => unreachable!(),
        }
    }
}

pub fn boxes(a: Vec<u32>) -> Vec<PaintFragment> {
    let mut rows = Vec::with_capacity(a[10] as usize);
    let mut i = a[8] as usize;
    while i != 0 {
        let r = &a[i + 4..];
        rows.push(PaintFragment {
            node: key(r),
            index: r[2],
            bounds: unrect(&r[3..]),
            visible_bounds: unrect(&r[7..]),
        });
        i = a[i] as usize;
    }
    assert_eq!(rows.len(), a[10] as usize);
    rows
}
pub fn constraints(a: Vec<u32>) -> HashMap<NodeKey, StickyConstraint> {
    use WritingMode::*;
    let mut rows = HashMap::new();
    let mut i = a[8] as usize;
    while i != 0 {
        let r = &a[i..];
        let edges = |at: usize| std::array::from_fn(|j| unit(r[at + j]));
        let writing = Writing {
            mode: [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr][r[31] as usize],
            direction: [Direction::Ltr, Direction::Rtl][r[32] as usize],
        };
        let old = rows.insert(
            key(&r[2..]),
            StickyConstraint {
                root: key(&r[4..]),
                epoch: Epoch(r[6] as u64 | ((r[7] as u64) << 32)),
                scroller: (r[8] != 0).then(|| key(&r[9..])),
                natural: edges(11),
                limits: edges(15),
                port: edges(19),
                insets: std::array::from_fn(|j| (r[23 + j * 2] != 0).then(|| unit(r[24 + j * 2]))),
                writing,
            },
        );
        assert!(old.is_none());
        i = r[0] as usize;
    }
    assert_eq!(rows.len(), a[10] as usize);
    rows
}
