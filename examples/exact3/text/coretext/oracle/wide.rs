// These are borrowed views of one lazily zero-filled mapping. Only the
// first header is read. Do not print a whole slice in a failure message.
#[cfg(target_pointer_width = "64")]
fn table_limits() {
    let limit = u32::MAX as usize;
    let bytes = vec![0u8; limit + 2];
    let mut state = vec![0; ct_face_slots().unwrap() as usize];
    let mut cases = 0;
    for n in [limit, limit + 1, limit + 2] {
        let table = &bytes[..n];
        let original = analyze_raw_tables_with_hyphen(Some(3), Some(45), Some(table), None, None);
        assert!(matches!(original, FaceSafety::OpenType { .. }));
        assert_eq!(cmap_gid(table, 31), None);
        assert_eq!(cmap_ascii_mask(table), None);
        let mut mask = [0; 2];
        let mut job = [8, 2];
        let accepted = n == limit;
        let raw = ct_analyze(3, 45, 1, table, &[], &[], &mut state);
        let gid = ct_gid(table, 31);
        let ascii = ct_ascii(table, &mut mask);
        let finish = ct_face_finish(&mut job, &[], table, &[], &[], &mut state);
        eprintln!("table length {n} raw {raw:?} glyph {gid:?} mask {ascii:?} finish {finish:?}");
        assert_eq!(raw.unwrap(), accepted);
        assert_eq!(gid.unwrap(), 65536);
        assert!(!ascii.unwrap());
        assert_eq!(finish.unwrap(), accepted);
        if !accepted {
            for i in 0..4 {
                let mut args = [&[][..]; 4];
                args[i] = table;
                let mut job = [8, 1 << i];
                assert!(
                    !ct_face_finish(&mut job, args[0], args[1], args[2], args[3], &mut state)
                        .unwrap()
                );
                if i != 0 {
                    assert!(!ct_analyze(
                        3,
                        45,
                        1 << (i - 1),
                        args[1],
                        args[2],
                        args[3],
                        &mut state
                    )
                    .unwrap());
                }
            }
        }
        cases += 1;
    }
    println!("table_length_cases {cases} table_max_bytes {limit}");
}
#[cfg(target_pointer_width = "32")]
fn table_limits() {
    println!("table_length_cases 0 table_max_bytes {}", u32::MAX);
}
