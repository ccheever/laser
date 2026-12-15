fn encoded(matrix: Option<Matrix>, reset: bool) -> [u8; 64] {
    let words: Option<[u32; 12]> = matrix.map(|m| {
        std::array::from_fn(|i| m.0[i / 4][i % 4].to_bits())
    });
    let mut bytes = [0; 64];
    assert_eq!(g3_native::g3_socket_encode(
        words.as_ref().map_or(&[][..], |v| &v[..]), reset, &mut bytes
    ).unwrap(), 64);
    bytes
}
