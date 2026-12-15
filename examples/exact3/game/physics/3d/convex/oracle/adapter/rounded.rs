use super::poly::{frame, kv, patch, rv, store};
use super::*;
use group_bridge as k;

pub(super) const SPAN_END: u32 = 0x4000_0000;
pub(super) fn clip_interval(span: &mut [f32; 2], [a, b]: [f32; 2]) {
    let z = k::p3_convex_clip_interval(span[0], span[1], a, b).unwrap();
    *span = [z.lo, z.hi];
}
pub(super) fn spans_face(axis: V, normal: V) -> bool {
    k::p3_convex_spans_face(kv(axis), kv(normal)).unwrap()
}
fn params(g: &Geometry) -> (f32, f32) {
    let Kind::Round { radius, half } = g.kind else {
        unreachable!()
    };
    (radius, half)
}
pub(super) fn core(g: &Geometry) -> ([V; 2], f32) {
    let (r, h) = params(g);
    let z = k::p3_convex_core(kv(g.centre), kv(g.axes[1]), h).unwrap();
    ([rv(z.a), rv(z.b)], r)
}
pub(super) fn closest(p: V, [a, b]: [V; 2]) -> V {
    rv(k::p3_convex_closest(kv(p), kv(a), kv(b)).unwrap())
}
pub(super) fn segments([a, b]: [V; 2], [c, d]: [V; 2]) -> (V, V) {
    let z = k::p3_convex_segments(kv(a), kv(b), kv(c), kv(d)).unwrap();
    (rv(z.a), rv(z.b))
}
pub(super) fn pair(a: &Geometry, b: &Geometry, last: V) -> Patch {
    let (ar, ah) = params(a);
    let (br, bh) = params(b);
    patch(
        k::p3_convex_pair(
            kv(a.centre),
            kv(a.axes[1]),
            ar,
            ah,
            kv(b.centre),
            kv(b.axes[1]),
            br,
            bh,
            kv(last),
        )
        .unwrap(),
    )
}
pub(super) fn against(a: &Geometry, b: &Geometry, cap: usize) -> Patch {
    patch(
        k::p3_convex_round_contact(&frame(a), &frame(b), store(b), cap.try_into().unwrap())
            .unwrap(),
    )
}
