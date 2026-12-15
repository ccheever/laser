pub(super) fn lo_index_compare() -> usize {
    let mut seed = 0xf3914041839;
    for i in 0..1_000_000 {
        let (units, keys) = lo_index_sample(&mut seed, i % 19);
        let original = lo_index_reference(&units, &keys);
        let port = lo_index(&units, &keys);
        assert_eq!(port.names, original.names, "{keys:?}");
        assert_eq!(port.prefixes, original.prefixes, "{keys:?}");
        assert_eq!(port.owners, original.owners, "{keys:?}");
    }
    1_000_000
}
