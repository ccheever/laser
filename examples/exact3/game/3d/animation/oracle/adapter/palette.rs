use exact_game_asset::skeleton::Matrix;
pub(super) fn encode_into<'a>(rows: impl Iterator<Item = &'a Matrix>, out: &mut [u8]) {
    let mut pos = 0;
    for matrix in rows {
        let words: [u32; 12] = std::array::from_fn(|i| matrix.0[i / 4][i % 4].to_bits());
        let n = g3_native::g3_palette_encode(&words, &mut out[pos..]).unwrap();
        if n == 0 {
            break;
        }
        pos += n as usize;
    }
}
