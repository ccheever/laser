// The native caller can lend a zero-length mutable slice, which a
// FixedArray in a K test cannot construct.
fn empty_scratch() {
    let mut key = [0xa5; 32];
    assert_eq!(k::cd_request_key_scoped(&[], &[], false, &mut [], &mut key), Ok(false));
    assert_eq!(key, [0xa5; 32]);
}
