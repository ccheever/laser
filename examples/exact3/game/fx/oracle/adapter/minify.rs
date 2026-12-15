// Runtime entry points, also usable from a standalone source inclusion.
use exact_game_fx::text_abi;
pub fn compact<const N: usize>(source: &str, shorten: bool) -> ([u8; N], usize) {
    let mut dst = [0; N];
    let len = text_abi::fx_compact(source.as_bytes(), shorten, &mut dst).unwrap();
    assert!(len <= N as u64);
    (dst, len as usize)
}
pub fn text<const N: usize>(packed: &([u8; N], usize)) -> &str {
    assert!(text_abi::fx_text(
        &packed.0,
        u32::try_from(packed.1).expect("FX span exceeds u32")
    )
    .unwrap());
    std::str::from_utf8(&packed.0[..packed.1]).unwrap()
}
