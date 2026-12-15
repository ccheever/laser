fn check_publication() {
    use ffi::*;
    let mut rows = [ClCompiledDef::default(); 2];
    let mut ranges = [ClRange::default(); 10];
    let header = [17, 3, 16, 10, 0, 0];
    let lengths = [1, 1, 2, 0, 3];
    for (end, ordinal, want) in [(9, 1, 5), (11, 1, 5), (10, 2, 2)] {
        assert_eq!(
            cl_components_publish(&header, &lengths, 3, end, ordinal, &mut rows, &mut ranges)
                .unwrap(),
            want
        );
        assert_eq!(rows, [ClCompiledDef::default(); 2]);
        assert_eq!(ranges, [ClRange::default(); 10]);
    }
    assert_eq!(
        cl_components_publish(&header, &lengths, 3, 10, 1, &mut rows, &mut ranges).unwrap(),
        0
    );
    assert_eq!(rows[1].id, 17);
    assert_eq!(
        ranges[5..]
            .iter()
            .map(|r| (r.start, r.length))
            .collect::<Vec<_>>(),
        [(3, 1), (4, 1), (5, 2), (7, 0), (7, 3)]
    );
}
