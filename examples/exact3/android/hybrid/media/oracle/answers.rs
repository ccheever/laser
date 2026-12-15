use crate::{transforms::TransformTail, vectors::VectorTail, video::VideoTail};
fn head(whole: bool, rem: &[u32], n: usize) -> Vec<u32> {
    let mut out = vec![u32::from(whole), rem.len() as u32, n as u32];
    out.extend(rem);
    out
}
pub fn video(t: &VideoTail) -> Vec<u32> {
    let mut out = head(t.whole, &t.removals, t.upserts.len());
    let mut p = 13 + 4 * t.removals.len() as u32;
    for row in &t.upserts {
        p += 13;
        out.extend([
            row.node,
            row.flags,
            u32::from(row.fit),
            p,
            row.src.len() as u32,
        ]);
        p += row.src.len() as u32;
    }
    out
}
pub fn vector(t: &VectorTail) -> Vec<u32> {
    let mut out = head(t.whole, &t.removals, t.upserts.len());
    for r in &t.upserts {
        out.extend([
            r.node,
            r.site,
            u32::from(r.flags),
            r.current_argb,
            r.overrides.len() as u32,
        ]);
        for v in &r.overrides {
            out.extend([
                v.rel_site,
                u32::from(v.flags),
                v.fill_argb,
                v.stroke_argb,
                v.current_argb,
            ]);
        }
    }
    out
}
pub fn transform(t: &TransformTail) -> Vec<u32> {
    let mut out = head(t.whole, &t.removals, t.upserts.len());
    for (id, x) in &t.upserts {
        out.push(*id);
        out.extend(x.map(f32::to_bits));
    }
    out
}
