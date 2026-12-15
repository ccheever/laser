use crate::*;

pub type U = LayoutUnit;
pub fn raw(v: U) -> u32 {
    v.raw() as u32
}
pub fn unit(x: u32) -> U {
    U::from_raw(x as i32)
}
pub fn sides(v: LayoutSides) -> [u32; 4] {
    [v.top, v.right, v.bottom, v.left].map(raw)
}
pub fn rect(v: LayoutRect) -> [u32; 4] {
    [v.x, v.y, v.width, v.height].map(raw)
}
pub fn unrect(d: &[u32]) -> LayoutRect {
    LayoutRect {
        x: unit(d[0]),
        y: unit(d[1]),
        width: unit(d[2]),
        height: unit(d[3]),
    }
}
pub fn unsides(d: &[u32]) -> LayoutSides {
    LayoutSides {
        top: unit(d[0]),
        right: unit(d[1]),
        bottom: unit(d[2]),
        left: unit(d[3]),
    }
}
pub fn overflow(v: u32) -> Overflow {
    use Overflow::*;
    [Visible, Hidden, Clip, Scroll, Auto][v as usize]
}
pub fn styled(op: u32, b: &BoxStyle, extra: &[u32]) -> [u32; 20] {
    let mut s = [0; 20];
    s[..6].copy_from_slice(&[
        op,
        b.overflow[0] as u32,
        b.overflow[1] as u32,
        b.writing.mode as u32,
        b.box_sizing as u32,
        b.aspect_ratio_content_box as u32,
    ]);
    s[6..10].copy_from_slice(&sides(b.border));
    s[10..14].copy_from_slice(&sides(b.scrollbar_gutter));
    s[14..14 + extra.len()].copy_from_slice(extra);
    s
}
pub fn offset_input(c: &StickyConstraint, p: LayoutPoint) -> Vec<u32> {
    let mut s = vec![
        22,
        raw(p.x),
        raw(p.y),
        c.writing.mode as u32,
        c.writing.direction as u32,
    ];
    for a in [c.natural, c.limits, c.port] {
        s.extend(a.map(raw));
    }
    for v in c.insets {
        s.extend([v.is_some() as u32, raw(v.unwrap_or_default())]);
    }
    s
}
