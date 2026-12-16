#[test]
fn gm_archive_loan_boundaries() {
    for n in [WINDOW - 1, WINDOW, WINDOW + 1, 2 * WINDOW + 1] {
        let bytes: Vec<u8> = (0..n).map(|i| (i * 31 + 3) as u8).collect();
        let gpu = "n".repeat(n);
        let seals = vec![[7; 32]; n / 32 + 1];
        let expected = original_archive::key_for(&bytes, &gpu, 0x103, seals.iter().copied());
        let key = key_for(&bytes, &gpu, 0x103, seals.iter().copied());
        assert_eq!(key, expected, "wide key");
        let mut saved = envelope(key, bytes.clone());
        assert_eq!(saved, original_archive::envelope(key, bytes), "wide envelope");
        assert_eq!(payload(&saved, key), original_archive::payload(&saved, key), "wide payload");
        saved[40 + WINDOW / 2] ^= 1;
        assert!(payload(&saved, key).is_none(), "wide corruption");
    }
}
