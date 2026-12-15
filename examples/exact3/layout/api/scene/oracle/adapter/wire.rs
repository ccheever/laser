use crate::*;
use alloc::{vec, vec::Vec};

pub const NONE: u32 = u32::MAX;
pub fn pack(hi: u32, lo: u32) -> u64 {
    (hi as u64) << 32 | lo as u64
}
pub fn node(n: NodeKey) -> u64 {
    pack(n.generation, n.index)
}
pub fn key(n: u64) -> NodeKey {
    NodeKey {
        index: n as u32,
        generation: (n >> 32) as u32,
    }
}
pub fn opt(v: Option<u32>) -> u64 {
    v.map_or(0, |x| pack(1, x))
}
pub fn some(v: u64) -> Option<u32> {
    (v >> 32 != 0).then_some(v as u32)
}
pub fn raw(v: LayoutUnit) -> u32 {
    v.raw() as u32
}
pub fn u(v: u64) -> LayoutUnit {
    LayoutUnit::from_raw(v as i32)
}
fn units(a: LayoutUnit, b: LayoutUnit) -> u64 {
    pack(raw(a), raw(b))
}
fn point(p: u64) -> LayoutPoint {
    LayoutPoint {
        x: u(p >> 32),
        y: u(p),
    }
}
fn rect(a: u64, b: u64) -> LayoutRect {
    LayoutRect {
        x: u(a >> 32),
        y: u(a),
        width: u(b >> 32),
        height: u(b),
    }
}
fn sides(a: u64, b: u64) -> LayoutSides {
    LayoutSides {
        top: u(a >> 32),
        right: u(a),
        bottom: u(b >> 32),
        left: u(b),
    }
}
fn bounds(r: LayoutRect) -> [u64; 2] {
    [units(r.x, r.y), units(r.width, r.height)]
}
pub fn xy(p: LayoutPoint) -> u64 {
    units(p.x, p.y)
}
fn geo(
    size: LayoutSize,
    lines: Option<LinesId>,
    overflow: LayoutRect,
    scroll: Option<&ScrollGeometry>,
    bases: Baselines,
    padding: LayoutSides,
    border: LayoutSides,
) -> [u64; 15] {
    let [o, s] = bounds(overflow);
    let [a, b] = scroll.map(|v| bounds(v.port)).unwrap_or_default();
    let [c, d] = scroll.map(|v| bounds(v.overflow)).unwrap_or_default();
    [
        units(size.width, size.height),
        opt(lines.map(|l| l.0)),
        o,
        s,
        scroll.is_some() as u64,
        a,
        b,
        c,
        d,
        opt(bases.first.map(raw)),
        opt(bases.last.map(raw)),
        units(padding.top, padding.right),
        units(padding.bottom, padding.left),
        units(border.top, border.right),
        units(border.bottom, border.left),
    ]
}
pub fn geometry(g: &[u64]) -> Geometry {
    Geometry {
        size: LayoutSize {
            width: u(g[0] >> 32),
            height: u(g[0]),
        },
        lines: some(g[1]).map(LinesId),
        overflow: rect(g[2], g[3]),
        scroll: (g[4] != 0).then(|| {
            Box::new(ScrollGeometry {
                port: rect(g[5], g[6]),
                overflow: rect(g[7], g[8]),
            })
        }),
        baselines: Baselines {
            first: some(g[9]).map(|v| u(v as u64)),
            last: some(g[10]).map(|v| u(v as u64)),
        },
        padding: sides(g[11], g[12]),
        border: sides(g[13], g[14]),
    }
}
pub fn row(f: &Fragment, dir: usize) -> [u64; 26] {
    let mut r = [0; 26];
    let g = geo(
        f.size,
        f.lines,
        f.overflow,
        f.scroll.as_deref(),
        f.baselines,
        f.padding,
        f.border,
    );
    r[..5].copy_from_slice(&[
        node(f.node),
        pack(f.index, f.key.0.0),
        f.key.1.0,
        g[0],
        pack(dir.try_into().unwrap(), f.children.len() as u32),
    ]);
    r[5..19].copy_from_slice(&g[1..]);
    r[19..].copy_from_slice(&[
        opt(f.bfc_block_offset.map(raw)),
        units(f.end_margin_strut.positive, f.end_margin_strut.negative),
        opt(f.exclusions_out.map(|x| x.0)),
        opt(f.break_token.map(|x| x.0)),
        f.out_of_flow.len() as u64,
        pack(
            f.proof as u32,
            (f.self_collapsing as u32) * 2 + f.provisional.is_some() as u32,
        ),
        f.provisional.map_or(0, |v| v.0),
    ]);
    r
}
pub fn view(a: &FragmentArena) -> (Vec<u64>, Vec<u64>) {
    let mut rows = vec![];
    let mut edges = vec![];
    for (id, (f, _)) in a.store.borrow().fragments.iter() {
        let at = id as usize * 26;
        if rows.len() < at + 26 {
            rows.resize(at + 26, 0)
        }
        rows[at..at + 26].copy_from_slice(&row(f, edges.len()));
        for (i, c) in f.children.iter().enumerate() {
            let chunk =
                if i % CHUNK_SIZE == 0 && f.children.chunk_ptr_eq(&f.children, i / CHUNK_SIZE) {
                    f.children.chunk_slice(i / CHUNK_SIZE).as_ptr() as usize as u64
                } else {
                    0
                };
            edges.extend([c.fragment.0 as u64, xy(c.offset), chunk]);
        }
    }
    (rows, edges)
}
pub fn record(k: SceneKey, g: Option<&Geometry>, p: Placement, tag: u64) -> [u64; 22] {
    let mut data = [0; 22];
    data[..7].copy_from_slice(&[
        tag,
        node(k.0),
        k.1 as u64,
        p.parent.map_or(0, |x| node(x.0)),
        opt(p.parent.map(|x| x.1)),
        xy(p.offset),
        p.ordinal as u64,
    ]);
    if let Some(g) = g {
        data[7..].copy_from_slice(&geo(
            g.size,
            g.lines,
            g.overflow,
            g.scroll.as_deref(),
            g.baselines,
            g.padding,
            g.border,
        ));
    }
    data
}
pub fn operation(op: &ReceiptOp) -> [u64; 22] {
    let blank = Placement::default();
    match op {
        ReceiptOp::Insert { key, record: r } => record(*key, Some(&r.geometry), r.placement, 0),
        ReceiptOp::Update { key, geometry } => record(*key, Some(geometry), blank, 1),
        ReceiptOp::Replace {
            key,
            parent,
            offset,
        } => record(
            *key,
            None,
            Placement {
                parent: *parent,
                offset: *offset,
                ..blank
            },
            2,
        ),
        ReceiptOp::Remove { key } => record(*key, None, blank, 3),
        ReceiptOp::Reorder { key, ordinal } => record(
            *key,
            None,
            Placement {
                ordinal: *ordinal,
                ..blank
            },
            4,
        ),
    }
}
pub fn read(r: &[u64]) -> (SceneKey, SceneRecord) {
    (
        (key(r[1]), r[2] as u32),
        SceneRecord {
            geometry: geometry(&r[7..]),
            placement: Placement {
                parent: some(r[4]).map(|i| (key(r[3]), i)),
                offset: point(r[5]),
                ordinal: r[6] as usize,
            },
        },
    )
}
pub fn decode(r: &[u64]) -> ReceiptOp {
    let (key, record) = read(r);
    match r[0] {
        0 => ReceiptOp::Insert { key, record },
        1 => ReceiptOp::Update {
            key,
            geometry: record.geometry,
        },
        2 => ReceiptOp::Replace {
            key,
            parent: record.placement.parent,
            offset: record.placement.offset,
        },
        3 => ReceiptOp::Remove { key },
        4 => ReceiptOp::Reorder {
            key,
            ordinal: record.placement.ordinal,
        },
        _ => unreachable!(),
    }
}
pub fn walk(
    a: &FragmentArena,
    root: FragmentId,
    origin: Option<[LayoutPos; 2]>,
) -> (Vec<u64>, Vec<u64>) {
    let (rows, edges) = view(a);
    let n = 1 + edges.len() / 3;
    let mut records = vec![0; n * 22];
    let mut pos = vec![0; n * 3];
    let [x, y] = origin.unwrap_or_default();
    let call = if origin.is_some() {
        scene_k::la_absolute_boxes
    } else {
        scene_k::la_fresh_walk
    };
    let count = call(
        &rows,
        &edges,
        root.0,
        x.raw(),
        y.raw(),
        &mut vec![0; n * 5],
        &mut vec![0; n * 2],
        &mut records,
        &mut pos,
    )
    .unwrap();
    assert_ne!(count, NONE);
    records.truncate(count as usize * 22);
    (records, pos)
}
