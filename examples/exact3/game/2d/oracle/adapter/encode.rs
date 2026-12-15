use crate::{g2 as k, Blend, Order};
include!("quad.rs");
pub(crate) fn uv([x, y, w, h]: [u32; 4], [aw, ah]: [u32; 2], flip: [bool; 2]) -> [f32; 4] {
    let mut bits = [0; 4];
    assert!(k::g2_uv(
        x,
        y,
        w,
        h,
        aw,
        ah,
        u32::from(flip[0]) | u32::from(flip[1]) << 1,
        &mut bits
    )
    .unwrap());
    bits.map(f32::from_bits)
}
pub(crate) fn encode_payload(
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 2],
    aux: u32,
    extra: u32,
) -> [u8; PAYLOAD] {
    let mut words = [0; 12];
    words[..4].copy_from_slice(&a.map(f32::to_bits));
    words[4..8].copy_from_slice(&b.map(f32::to_bits));
    words[8..10].copy_from_slice(&c.map(f32::to_bits));
    words[10..].copy_from_slice(&[aux, extra]);
    let mut dst = [0; PAYLOAD];
    assert!(k::g2_encode_payload(&words, &mut dst).unwrap());
    dst
}
pub(crate) fn pack_word1(kind: u32, blend: Blend, order: Order, glyph: u8, layer: i16) -> u32 {
    k::g2_word(
        kind,
        blend as u32,
        matches!(order, Order::Y) as u32,
        glyph.into(),
        layer as u16 as u32,
    )
    .unwrap()
}
pub(crate) fn opaque_alpha(name: &'static str, blend: Blend, alpha: u8) {
    if k::g2_alpha(blend as u32, alpha.into()).unwrap() != 0 {
        crate::refusal::alpha(name);
    }
}
