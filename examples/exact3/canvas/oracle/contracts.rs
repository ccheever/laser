// The host passes initialized buffers. Violations of length contracts
// must be rejected before the first edit, including on a cache hit.
fn storage_contracts() {
    let key = ffi::canvas_ImageKey {
        start: 0,
        size: 1,
        id: 7,
    };
    let mut entry = key;
    let mut pool = *b"aa";
    let mut args = [0.; 1];
    assert!(ffi::canvas_image_key(
        b"a",
        &[key],
        8,
        &mut pool,
        &mut [0, 0],
        &mut entry,
        &mut args
    )
    .is_err());
    assert_eq!(entry, key);
    let mut order = [0; 3];
    assert!(ffi::canvas_image_key(
        b"a",
        &[key],
        8,
        &mut pool,
        &mut order,
        &mut entry,
        &mut [0.; 2]
    )
    .is_err());
    let mut shape = [0; 12];
    let mut point = [0.; 4];
    assert!(
        ffi::canvas_path_snapshot(b"x", &[0; 13], &[0.; 4], &mut [0], &mut shape, &mut point)
            .is_err()
    );
    assert!(
        ffi::canvas_path_snapshot(b"x", &[0; 12], &[0.; 5], &mut [0], &mut shape, &mut point)
            .is_err()
    );
    let values = [
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
    ];
    for start in 0..values.len() {
        let cursor = std::array::from_fn::<_, 4, _>(|k| values[(start + k) % values.len()]);
        assert!(ffi::canvas_path_snapshot(
            b"x",
            &[0; 12],
            &cursor,
            &mut [0],
            &mut shape,
            &mut point
        )
        .unwrap());
        assert_eq!(cursor.map(f64::to_bits), point.map(f64::to_bits));
    }
}
