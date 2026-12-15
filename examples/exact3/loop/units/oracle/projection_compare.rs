pub(super) fn lo_projection_compare() -> usize {
    let mut seed = 0x5dc3df0;
    let units = lo_empty();
    for i in 0..1_000_000 {
        let keys = lo_projection_sample(&mut seed, i % 19);
        let (words, text) = lo_index_pack(&units, &keys);
        assert_eq!(
            lo_projection_plan(&words, &text),
            lo_projection_reference(&keys)
        );
    }
    1_000_000
}
