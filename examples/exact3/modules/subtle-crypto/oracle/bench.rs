const ROUNDS: usize = 10000;
fn once(k_arm: bool) -> Vec<u8> {
    let key = std::hint::black_box([7u8; 32]);
    if k_arm {
        let mut dst = vec![0; 22];
        assert_eq!(
            k::sc_gcm(false, &key, &[9; 12], b"aad", b"exact3", &mut dst).unwrap(),
            0
        );
        dst
    } else {
        exact_subtle_crypto::aes_gcm_encrypt(&key, &[9; 12], b"aad", b"exact3").unwrap()
    }
}
