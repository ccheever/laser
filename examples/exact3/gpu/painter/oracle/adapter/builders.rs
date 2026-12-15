use crate::{PathVerb, Transform};

pub fn matrix(mode: u32, src: &[f32]) -> Transform {
    let mut dst = [0; 6];
    let bits = src.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert!(gp_k::gp_matrix(mode, &bits, &mut dst).unwrap());
    Transform(dst.map(f32::from_bits))
}

pub(crate) fn unpack(v: &[u32]) -> PathVerb {
    let p = |i: usize| [f32::from_bits(v[i]), f32::from_bits(v[i + 1])];
    match v[0] {
        0 => PathVerb::Move(p(1)),
        1 => PathVerb::Line(p(1)),
        2 => PathVerb::Quad(p(1), p(3)),
        3 => PathVerb::Cubic(p(1), p(3), p(5)),
        4 => PathVerb::QuarterArc(p(1), p(3), p(5)),
        5 => PathVerb::Close,
        _ => unreachable!(),
    }
}
pub fn append(dst: &mut Vec<PathVerb>, tag: u32, p: &[f32]) {
    let mut src = [0; 7];
    src[0] = tag;
    for (i, x) in p.iter().enumerate() {
        src[1 + i] = x.to_bits();
    }
    let mut v = [0; 7];
    match gp_k::gp_append_verb(&src, &mut v).unwrap() {
        0 => {}
        7 => dst.push(unpack(&v)),
        _ => unreachable!(),
    }
}
pub fn rect(params: &[f32]) -> Vec<PathVerb> {
    let src = params.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let mut dst = [0; 70];
    let n = gp_k::gp_box_path(&src, &mut dst).unwrap();
    dst[..n as usize].chunks_exact(7).map(unpack).collect()
}
