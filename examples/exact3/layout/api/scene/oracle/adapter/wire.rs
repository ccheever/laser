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
        pack(f.index, f.key.0 .0),
        f.key.1 .0,
        g[0],
        pack(
            dir.try_into().unwrap(),
            f.children.len().try_into().unwrap(),
        ),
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
pub fn words(n: usize, stride: usize) -> usize {
    let count = n.checked_mul(stride).unwrap();
    u32::try_from(count).expect("scene loan exceeds u32") as usize
}
/// The fragments a call can reach: the named ids and, unless `flat`, every
/// fragment below a live one. Local ids keep the arena's order, so K's
/// priority by id is unchanged. A named id that is not live gets a vacant
/// row (word 4 is all ones), which K reports as an unknown fragment.
pub struct Projection {
    pub rows: Vec<u64>,
    pub edges: Vec<u64>,
    pub ids: Vec<u32>,
}
impl Projection {
    pub fn local(&self, id: u32) -> u32 {
        self.ids.binary_search(&id).map_or(NONE, |i| i as u32)
    }
    pub fn global(&self, local: u64) -> u32 {
        self.ids[usize::try_from(local).unwrap()]
    }
}
/// The named ids and, unless `flat`, every fragment below a live one, in
/// ascending order.
pub fn reach(a: &FragmentArena, named: &[u32], flat: bool) -> Vec<u32> {
    use crate::no_std_collections::HashSet;
    let store = a.store.borrow();
    let mut seen: HashSet<u32> = named.iter().copied().filter(|&id| id != NONE).collect();
    let mut stack: Vec<u32> = seen.iter().copied().collect();
    while let Some(id) = stack.pop() {
        if flat {
            break;
        }
        if let Some((f, _)) = store.fragments.get(&FragmentId(id)) {
            for c in f.children.iter() {
                if seen.insert(c.fragment.0) {
                    stack.push(c.fragment.0);
                }
            }
        }
    }
    let mut ids: Vec<u32> = seen.into_iter().collect();
    ids.sort_unstable();
    ids
}
pub fn project(a: &FragmentArena, named: &[u32], flat: bool) -> Projection {
    let ids = reach(a, named, flat);
    let store = a.store.borrow();
    let mut rows = vec![0; words(ids.len(), 26)];
    let mut edges = vec![];
    for (at, id) in rows.chunks_exact_mut(26).zip(&ids) {
        let Some((f, _)) = store.fragments.get(&FragmentId(*id)) else {
            at[4] = u64::MAX;
            continue;
        };
        at.copy_from_slice(&row(f, edges.len()));
        if flat {
            continue;
        }
        for (i, c) in f.children.iter().enumerate() {
            let chunk =
                if i % CHUNK_SIZE == 0 && f.children.chunk_ptr_eq(&f.children, i / CHUNK_SIZE) {
                    f.children.chunk_slice(i / CHUNK_SIZE).as_ptr() as usize as u64
                } else {
                    0
                };
            let local = ids.binary_search(&c.fragment.0).unwrap() as u64;
            edges.extend([local, xy(c.offset), chunk]);
        }
    }
    assert!(u32::try_from(edges.len()).is_ok(), "scene loan exceeds u32");
    Projection { rows, edges, ids }
}
/// Whether `id` is live, answered by K from the fragment's own row.
pub fn live(a: &FragmentArena, id: u32) -> bool {
    let p = project(a, &[id], true);
    scene_k::la_scene_live(&p.rows, p.local(id)).unwrap()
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
                ordinal: r[6].try_into().unwrap(),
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
) -> (Vec<u64>, Vec<u64>, Vec<u64>) {
    let p = project(a, &[root.0], false);
    let n = 1 + p.edges.len() / 3;
    let mut records = vec![0; words(n, 22)];
    let mut pos = vec![0; words(n, 3)];
    let mut map = vec![0; words(n, 2)];
    let [x, y] = origin.unwrap_or_default();
    let call = if origin.is_some() {
        scene_k::la_absolute_boxes
    } else {
        scene_k::la_fresh_walk
    };
    let count = call(
        &p.rows,
        &p.edges,
        p.local(root.0),
        x.raw(),
        y.raw(),
        &mut vec![0; words(n, 5)],
        &mut map,
        &mut records,
        &mut pos,
    )
    .unwrap();
    assert!(count != NONE, "unknown fragment");
    records.truncate(count as usize * 22);
    for at in pos.chunks_exact_mut(3).take(count as usize) {
        at[2] = u64::from(p.global(at[2]));
    }
    (records, pos, map)
}
pub fn space(s: &ConstraintSpace) -> [u64; 37] {
    let mut r = [0; 37];
    for i in 0..2 {
        match s.available[i] {
            Available::Definite(v) => r[i * 2 + 1] = raw(v) as u64,
            Available::MinContent => r[i * 2] = 1,
            Available::MaxContent => r[i * 2] = 2,
        }
        if let Some((v, d)) = s.fixed[i] {
            r[4 + i * 3..7 + i * 3].copy_from_slice(&[1, raw(v) as u64, d.0 as u64]);
        }
        if let Some(v) = s.percent_basis[i] {
            r[10 + i * 2..12 + i * 2].copy_from_slice(&[1, raw(v) as u64]);
        }
        r[14 + i] = s.ignore_own_size[i] as u64;
        r[16 + i] = s.ignore_own_bounds[i] as u64;
    }
    r[18] = s.layout_root as u64;
    r[19] = s.new_formatting_context as u64;
    r[20] = raw(s.margin_strut.positive) as u64;
    r[21] = raw(s.margin_strut.negative) as u64;
    if let Some(p) = s.bfc_offset {
        r[22..25].copy_from_slice(&[1, raw(p.x) as u64, raw(p.y) as u64]);
    }
    if let Some(v) = s.clearance_floor {
        r[25..27].copy_from_slice(&[1, raw(v) as u64]);
    }
    if let Some(v) = s.exclusions {
        r[27..29].copy_from_slice(&[1, v.0 as u64]);
    }
    if let Some(v) = s.fragmentainer {
        r[29..32].copy_from_slice(&[1, raw(v.available_block) as u64, v.break_rules.0 as u64]);
    }
    if let Some(v) = s.incoming_break {
        r[32..34].copy_from_slice(&[1, v.0 as u64]);
    }
    r[34] = s.env.0;
    r[35] = s.writing.mode as u64;
    r[36] = s.writing.direction as u64;
    r
}
pub fn flow(o: &OutOfFlow) -> [u64; 13] {
    let a = o.static_rect.unwrap_or(StaticPositionRect {
        size: LayoutSize::default(),
        align: [StaticAlignment::Near; 2],
    });
    let b = o.containing_block.unwrap_or_default();
    let [p, s] = bounds(b.padding_box);
    [
        node(o.node),
        xy(o.static_position),
        o.static_writing.mode as u64,
        o.static_writing.direction as u64,
        o.static_rect.is_some() as u64,
        units(a.size.width, a.size.height),
        a.align[0] as u64,
        a.align[1] as u64,
        o.containing_block.is_some() as u64,
        p,
        s,
        b.writing.mode as u64,
        b.writing.direction as u64,
    ]
}
pub fn fragment(f: &Fragment) -> Vec<u64> {
    let mut data = row(f, 0).to_vec();
    data.extend(
        f.children
            .iter()
            .flat_map(|c| [c.fragment.0 as u64, xy(c.offset)]),
    );
    data.extend(f.out_of_flow.iter().flat_map(flow));
    data
}
pub fn placed(c: &[u64]) -> PlacedChild {
    PlacedChild {
        fragment: FragmentId(c[0] as u32),
        offset: point(c[1]),
    }
}
pub fn exclusion(v: &ExclusionSpace) -> Vec<u64> {
    let mut data = vec![v.rects.len() as u64];
    for r in &v.rects {
        data.extend(bounds(r.rect));
        data.push(r.side as u64);
    }
    data
}
pub fn line(l: &LineRecord) -> Vec<u64> {
    let mut d = vec![
        l.bytes.start as u64,
        l.bytes.end as u64,
        l.source.start as u64,
        l.source.end as u64,
        xy(l.origin),
        raw(l.height) as u64,
        raw(l.baseline) as u64,
        raw(l.used) as u64,
        l.forced as u64,
        l.glyphs.len() as u64,
        l.text_ranges.len() as u64,
        l.selection_extension.is_some() as u64,
    ];
    d.extend(
        l.selection_extension
            .as_ref()
            .map(|v| {
                [
                    v.source.start as u64,
                    v.source.end as u64,
                    raw(v.advance) as u64,
                ]
            })
            .unwrap_or_default(),
    );
    d.extend([
        units(l.inline_extent[0], l.inline_extent[1]),
        l.atomics.len() as u64,
    ]);
    for g in &l.glyphs {
        d.extend([
            g.glyph.id as u64,
            g.glyph.cluster as u64,
            g.face as u64,
            g.glyph.advance.to_bits() as u64,
            g.glyph.x_offset.to_bits() as u64,
            g.glyph.y_offset.to_bits() as u64,
            g.source.start as u64,
            g.source.end as u64,
            xy(g.position),
        ]);
    }
    for a in &l.atomics {
        d.extend([node(a.node), a.source.start as u64, a.source.end as u64]);
        d.extend(bounds(a.bounds));
    }
    for r in &l.text_ranges {
        d.extend([
            r.character as u64,
            r.source.start as u64,
            r.source.end as u64,
            xy(r.position),
            raw(r.width) as u64,
        ]);
    }
    d
}
pub fn lines(block: &[LineRecord]) -> Vec<u64> {
    let mut data = vec![block.len() as u64];
    data.extend(block.iter().flat_map(line));
    data
}
pub fn tree(t: &CanonicalTree) -> Vec<u64> {
    let mut d = vec![t.root.0 as u64, t.fragments.len() as u64];
    d.extend(t.fragments.iter().flat_map(fragment));
    d.push(t.spaces.len() as u64);
    d.extend(t.spaces.iter().flat_map(space));
    d.push(t.exclusions.len() as u64);
    d.extend(t.exclusions.iter().flat_map(exclusion));
    d.push(t.lines.len() as u64);
    d.extend(t.lines.iter().flat_map(|l| lines(l)));
    d.push(t.breaks.len() as u64);
    for b in &t.breaks {
        d.push(b.len() as u64);
        d.extend(b.iter().map(|v| *v as u64));
    }
    d
}
