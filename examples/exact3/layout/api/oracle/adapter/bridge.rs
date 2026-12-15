// Scratch-only conversion between the public Rust types and K transport.
// All operands are fixed width. No Rust computation of geometry or policy.
use crate::*;
type U = LayoutUnit;
type Words = [u32; 64];
fn raw(x: U) -> u32 {
    x.raw() as u32
}
pub fn unit(x: u32) -> U {
    U::from_raw(x as i32)
}
pub fn call(src: &[u32]) -> Words {
    let mut args = [0; 64];
    args[..src.len()].copy_from_slice(src);
    let mut dst = [0; 64];
    assert!(layout_k::la_probe(&args, &mut dst).unwrap() > 0);
    dst
}
pub fn key(k: NodeKey) -> Words {
    call(&[2, k.index, k.generation])
}
pub fn writing(w: Writing) -> [bool; 2] {
    let d = call(&[3, w.mode as u32, w.direction as u32]);
    [d[2] != 0, d[3] != 0]
}
pub fn baseline(b: Baselines, last: bool, container: u32, item: u32, height: u32) -> Words {
    call(&[
        5,
        b.first.is_some() as u32,
        raw(b.first.unwrap_or_default()),
        b.last.is_some() as u32,
        raw(b.last.unwrap_or_default()),
        last as u32,
        container,
        item,
        height,
    ])
}
fn put64(w: &mut [u32], x: u64) {
    w[0] = x as u32;
    w[1] = (x >> 32) as u32;
}
fn wide(w: &[u32]) -> u64 {
    u64::from(w[0]) | (u64::from(w[1]) << 32)
}
pub fn deps(a: SubtreeDeps, b: SubtreeDeps, c: SubtreeDeps) -> SubtreeDeps {
    let mut w = [0; 64];
    w[0] = 8;
    for (i, d) in [a, b, c].into_iter().enumerate() {
        for (j, val) in [
            d.percentage[0],
            d.percentage[1],
            d.calc[0],
            d.calc[1],
            d.available_block,
            d.viewport,
            d.clearance,
            d.nan_lengths,
        ]
        .into_iter()
        .enumerate()
        {
            put64(&mut w[1 + i * 16 + 2 * j..], val);
        }
    }
    let d = call(&w);
    SubtreeDeps {
        percentage: [wide(&d), wide(&d[2..])],
        calc: [wide(&d[4..]), wide(&d[6..])],
        available_block: wide(&d[8..]),
        viewport: wide(&d[10..]),
        clearance: wide(&d[12..]),
        nan_lengths: wide(&d[14..]),
    }
}
pub fn hints(tag: u32, hints: &[SubtreeHints]) -> Words {
    let mut w = [0; 64];
    w[0] = tag;
    for (i, h) in hints.iter().enumerate() {
        put64(&mut w[1 + 5 * i..], h.unproven_natural_height);
        put64(&mut w[3 + 5 * i..], h.intrinsic_depends_on_block);
        w[5 + 5 * i] = u32::from(h.node_flags);
    }
    call(&w)
}
pub fn replace(a: SubtreeHints, b: SubtreeHints, c: SubtreeHints) -> SubtreeHints {
    let d = hints(9, &[a, b, c]);
    SubtreeHints {
        unproven_natural_height: wide(&d),
        intrinsic_depends_on_block: wide(&d[2..]),
        node_flags: d[4] as u8,
    }
}
fn sides(x: LayoutSides) -> [u32; 4] {
    [x.top, x.right, x.bottom, x.left].map(raw)
}
fn container(w: &mut Words, c: PositioningContainer) {
    let r = c.padding_box;
    w[11..15].copy_from_slice(&[r.x, r.y, r.width, r.height].map(raw));
    w[15] = c.writing.mode as u32;
    w[16] = c.writing.direction as u32;
}
fn flow(f: OutOfFlow, op: u32) -> Words {
    let mut w = [0; 64];
    w[..6].copy_from_slice(&[
        op,
        raw(f.static_position.x),
        raw(f.static_position.y),
        f.static_writing.mode as u32,
        f.static_writing.direction as u32,
        f.static_rect.is_some() as u32,
    ]);
    if let Some(r) = f.static_rect {
        w[6..10].copy_from_slice(&[
            raw(r.size.width),
            raw(r.size.height),
            r.align[0] as u32,
            r.align[1] as u32,
        ]);
    }
    w[10] = f.containing_block.is_some() as u32;
    if let Some(c) = f.containing_block {
        container(&mut w, c);
    }
    w[28] = f.node.index;
    w[29] = f.node.generation;
    w
}
pub fn offer(f: OutOfFlow, axis: usize, origin: U, size: U) -> U {
    let mut w = flow(f, 10);
    w[17] = axis as u32;
    w[19] = raw(origin);
    w[20] = raw(size);
    unit(call(&w)[0])
}
pub fn offset(
    f: OutOfFlow,
    axis: usize,
    extent: U,
    margins: LayoutSides,
    c: PositioningContainer,
) -> U {
    let mut w = flow(f, 10);
    container(&mut w, c);
    w[17] = axis as u32;
    w[18] = raw(extent);
    w[21..25].copy_from_slice(&sides(margins));
    unit(call(&w)[1])
}
pub fn forward(
    mut f: OutOfFlow,
    p: LayoutPoint,
    frag: &Fragment,
    tree: &dyn LayoutTree,
) -> OutOfFlow {
    let mut w = flow(f, 14);
    w[17..21].copy_from_slice(&[p.x, p.y, frag.size.width, frag.size.height].map(raw));
    loop {
        let request = call(&w)[0];
        match request {
            0 => break,
            1 => {
                let s = tree.style(frag.node);
                w[21..26].copy_from_slice(&[
                    s.position as u32,
                    s.writing.mode as u32,
                    s.writing.direction as u32,
                    s.overflow[0] as u32,
                    s.overflow[1] as u32,
                ]);
                w[30..34].copy_from_slice(&sides(s.border));
                w[34..38].copy_from_slice(&sides(s.scrollbar_gutter));
            }
            2 => w[26] = tree.style(f.node).position as u32,
            _ => unreachable!(),
        }
        assert!(request > w[27]);
        w[27] = request;
    }
    w[0] = 11;
    let d = call(&w);
    f.static_position = LayoutPoint {
        x: unit(d[0]),
        y: unit(d[1]),
    };
    f.containing_block = (d[2] != 0).then(|| PositioningContainer {
        padding_box: LayoutRect {
            x: unit(d[3]),
            y: unit(d[4]),
            width: unit(d[5]),
            height: unit(d[6]),
        },
        writing: Writing {
            mode: [
                WritingMode::HorizontalTb,
                WritingMode::VerticalRl,
                WritingMode::VerticalLr,
                WritingMode::SidewaysRl,
                WritingMode::SidewaysLr,
            ][d[7] as usize],
            direction: [Direction::Ltr, Direction::Rtl][d[8] as usize],
        },
    });
    f
}
pub fn fixed(size: [U; 2]) -> LeafMetrics {
    let d = call(&[17, raw(size[0]), raw(size[1])]);
    assert_eq!(&d[7..9], &[0, 0]);
    LeafMetrics {
        size: [unit(d[0]), unit(d[1])],
        has_natural_size: d[2] != 0,
        contributions: [
            MinMaxSizes {
                min_content: unit(d[3]),
                max_content: unit(d[4]),
            },
            MinMaxSizes {
                min_content: unit(d[5]),
                max_content: unit(d[6]),
            },
        ],
        ratio: None,
        baseline: None,
    }
}
fn metrics(w: &mut [u32], m: LeafMetrics) {
    w[..2].copy_from_slice(&m.size.map(raw));
    for (i, p) in m.contributions.iter().enumerate() {
        w[2 + i * 2] = raw(p.min_content);
        w[3 + i * 2] = raw(p.max_content);
    }
    w[6] = m.ratio.is_some() as u32;
    put64(&mut w[7..], m.ratio.unwrap_or_default().to_bits());
}
pub fn valid(m: LeafMetrics, known: [Option<U>; 2]) -> bool {
    let mut w = [0; 64];
    w[0] = 16;
    metrics(&mut w[1..], m);
    for (i, x) in known.iter().enumerate() {
        w[10 + 2 * i] = x.is_some() as u32;
        w[11 + 2 * i] = raw(x.unwrap_or_default());
    }
    call(&w)[0] != 0
}
pub fn measure(source: &dyn MeasureLeaf, axes: [HostAxis; 2]) -> Result<[U; 2], LeafFailure> {
    let d = call(&[19]);
    let known = [
        (d[0] != 0).then(|| unit(d[1])),
        (d[2] != 0).then(|| unit(d[3])),
    ];
    let mut w = [0; 64];
    w[0] = 1;
    w[1..3].copy_from_slice(&axes.map(|a| a as u32));
    match source.measure(known) {
        Ok(m) => metrics(&mut w[3..], m),
        Err(e) => w[12] = 1 + e as u32,
    }
    let d = call(&w);
    assert_eq!(d[0], 1);
    match d[1] {
        0 => Ok([unit(d[5]), unit(d[7])]),
        1 => Err(LeafFailure::Unavailable),
        2 => Err(LeafFailure::InvalidReply),
        3 => Err(LeafFailure::HasChildren),
        _ => unreachable!(),
    }
}
pub fn block(axes: [HostAxis; 2], extent: [U; 2], r: LayoutRect, margin: [U; 2]) -> Words {
    let mut w = [0; 64];
    w[0] = 1;
    w[1..3].copy_from_slice(&axes.map(|a| a as u32));
    w[3..5].copy_from_slice(&extent.map(raw));
    w[13..19].copy_from_slice(&[r.x, r.y, r.width, r.height, margin[0], margin[1]].map(raw));
    let d = call(&w);
    assert_eq!(d[1], 0);
    d
}
fn position(n: u32) -> Position {
    [
        Position::Static,
        Position::Relative,
        Position::Absolute,
        Position::Fixed,
        Position::Sticky,
    ][n as usize]
}
pub fn layer(authored: &BoxStyle) -> BoxStyle {
    let mut s = authored.clone();
    s.position = position(call(&[18, 0, 0, 0, 0, s.position as u32])[0]);
    s
}
const ERRORS: [UnitDiagnostic; 7] = [
    UnitDiagnostic::NanInput,
    UnitDiagnostic::Saturated,
    UnitDiagnostic::ZeroDenominator,
    UnitDiagnostic::FactorClamped,
    UnitDiagnostic::NeedsIntrinsicSize,
    UnitDiagnostic::NeedsIntrinsicSize,
    UnitDiagnostic::NeedsIntrinsicSize,
];
pub fn root(
    axes: [HostAxis; 2],
    extent: [U; 2],
    s: &BoxStyle,
    calc: &CalcTable,
) -> Result<BoxStyle, UnitDiagnostic> {
    let mut w = [0; 64];
    w[0] = 15;
    w[1..3].copy_from_slice(&axes.map(|x| x as u32));
    w[3..5].copy_from_slice(&extent.map(raw));
    w[5] = s.position as u32;
    w[6] = s.box_sizing as u32;
    w[7..11].copy_from_slice(&sides(s.border));
    // Preserve unedited length payloads in the caller, addressed by slot.
    for (i, l) in s
        .padding
        .into_iter()
        .chain(s.inset)
        .chain(s.margin)
        .chain(s.size)
        .chain(s.max_size)
        .enumerate()
    {
        let pair = match l {
            LengthValue::Auto => [0, 0],
            LengthValue::Px(x) => [1, x.to_bits()],
            LengthValue::Percent(_) => [2, i as u32],
            LengthValue::AuthoredPercent(_) => [3, i as u32],
            LengthValue::Calc(_) => [4, i as u32],
            LengthValue::Keyword(_) => [5, i as u32],
        };
        w[11 + 2 * i..13 + 2 * i].copy_from_slice(&pair);
    }
    let args = [
        s.padding[0],
        s.padding[1],
        s.padding[2],
        s.padding[3],
        s.inset[0],
        s.inset[2],
        s.max_size[0],
        s.max_size[1],
    ];
    loop {
        let d = call(&w);
        match d[23] {
            9 => return Err(ERRORS[d[1] as usize - 1]),
            0 => {
                let mut out = s.clone();
                out.position = position(d[2]);
                for (i, slot) in out
                    .inset
                    .iter_mut()
                    .chain(&mut out.margin)
                    .chain(&mut out.max_size)
                    .enumerate()
                {
                    *slot = match d[3 + 2 * i] {
                        0 => LengthValue::Auto,
                        1 => LengthValue::Px(f32::from_bits(d[4 + 2 * i])),
                        _ => *slot,
                    };
                }
                return Ok(out);
            }
            n => {
                assert!(n > w[59]);
                w[59] = n;
                let i = n as usize - 1;
                let reply = match resolve_length(args[i], Some(unit(d[24])), calc) {
                    Ok(None) => [0, 0],
                    Ok(Some(x)) => [1, raw(x)],
                    Err(UnitDiagnostic::NeedsIntrinsicSize) => [8, 0],
                    Err(e) => [2 + ERRORS.iter().position(|v| *v == e).unwrap() as u32, 0],
                };
                w[43 + 2 * i..45 + 2 * i].copy_from_slice(&reply);
            }
        }
    }
}

pub fn page_slot(kind: u32, index: u32, generation: u32, scene: u32) -> u128 {
    let dst = call(&[22, kind, index, generation, scene]);
    u128::from(wide(&dst)) | (u128::from(wide(&dst[2..])) << 64)
}
