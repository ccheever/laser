use super::poly::{frame, kv, patch, store};
use super::*;
use group_bridge as k;

fn words(v: V) -> [u32; 3] {
    [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]
}
fn vec_from(s: &[u32]) -> V {
    V::new(
        f32::from_bits(s[0]),
        f32::from_bits(s[1]),
        f32::from_bits(s[2]),
    )
}

pub(super) fn plane(poly: &mut Vec<V>, buffer: &mut Vec<V>, origin: V, inward: V) {
    let src: Vec<_> = poly.iter().copied().flat_map(words).collect();
    let mut dst = vec![0; 2 * src.len()];
    let n = k::p3_clip_plane(&src, kv(origin), kv(inward), &mut dst).unwrap();
    buffer.clear();
    buffer.extend(dst[..3 * n as usize].chunks_exact(3).map(vec_from));
    std::mem::swap(poly, buffer);
}

pub(super) fn feature(g: &Geometry, face: usize, p: V) -> u32 {
    k::p3_convex_feature(&frame(g), store(g), face.try_into().unwrap(), kv(p)).unwrap()
}

pub(super) fn reduce(n: V, v: &mut [Witness]) -> Patch {
    let mut rows = Vec::with_capacity(8 * v.len());
    for w in v.iter() {
        rows.extend(words(w.a));
        rows.extend(words(w.b));
        rows.extend(w.feature);
    }
    let result = k::p3_reduce(kv(n), &mut rows).unwrap();
    for (w, s) in v.iter_mut().zip(rows.chunks_exact(8)) {
        *w = Witness {
            a: vec_from(s),
            b: vec_from(&s[3..]),
            feature: [s[6], s[7]],
        };
    }
    patch(result)
}
