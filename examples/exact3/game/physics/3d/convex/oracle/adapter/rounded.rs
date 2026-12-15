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

fn incoming(p:Patch)->k::P3Patch{
    let [p0,p1,p2,p3]=p.points.map(|w|k::P3Witness{a:kv(w.a),b:kv(w.b),i:w.feature[0],j:w.feature[1]});
    k::P3Patch{n:kv(p.n),p0,p1,p2,p3,count:p.count as _,degraded:p.degraded,
        has_lower:p.lower_bound.is_some(),lower:p.lower_bound.unwrap_or_default()}
}
pub(super) fn probe_flip(p:Patch)->Patch{patch(k::p3_convex_flip(&incoming(p)).unwrap())}
pub(super) fn probe_span([a,b]:[V;2],r:f32,g:&Geometry,p:Patch)->Patch{
    let seg=k::P3ConvexPair{a:kv(a),b:kv(b)};
    patch(k::p3_convex_span(&seg,r,&frame(g),store(g),&incoming(p)).unwrap())
}
pub(super) fn probe_simplex(pts:&[Witness])->(Witness,Vec<Witness>){
    let mut data=[0;32];
    for (w,p) in data.chunks_exact_mut(8).zip(pts){
        w[..6].copy_from_slice(&[p.a.x,p.a.y,p.a.z,p.b.x,p.b.y,p.b.z].map(f32::to_bits));
        w[6..].copy_from_slice(&p.feature);
    }
    let r=k::p3_gjk_reduce(&mut data,pts.len() as _).unwrap();
    let v=|w:&[u32]|V::new(f32::from_bits(w[0]),f32::from_bits(w[1]),f32::from_bits(w[2]));
    let kept=data[..8*r.count as usize].chunks_exact(8).map(|w|Witness{a:v(w),b:v(&w[3..]),feature:[w[6],w[7]]}).collect();
    (Witness{a:rv(r.hit.a),b:rv(r.hit.b),feature:[r.hit.i,r.hit.j]},kept)
}
pub(super) fn probe_better(separation:f32,best:f32,q:V,extreme:V,n:V)->bool{
    k::p3_round_better(separation,best,kv(q),kv(extreme),kv(n)).unwrap()
}
pub(super) fn probe_seen(pts:&[Witness],w:Witness)->bool{
    let mut data=[0;32];
    for (r,p) in data.chunks_exact_mut(8).zip(pts){
        r[..6].copy_from_slice(&[p.a.x,p.a.y,p.a.z,p.b.x,p.b.y,p.b.z].map(f32::to_bits));
        r[6..].copy_from_slice(&p.feature);
    }
    let next=k::P3Witness{a:kv(w.a),b:kv(w.b),i:w.feature[0],j:w.feature[1]};
    k::p3_gjk_seen(&data,pts.len() as _,&next).unwrap()
}
