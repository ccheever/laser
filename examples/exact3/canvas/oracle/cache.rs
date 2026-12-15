// Exercise the actual mutable row ABI. Local K fixed arrays of records
// cannot be borrowed as edit Slice[Row] by a K test.
fn cache_cases() {
    let mut rows = [ffi::canvas_Swatch::default(); 8];
    let mut pool = Vec::new();
    let mut keys = std::collections::VecDeque::new();
    let mut size = [0];
    for key in [
        "",
        "currentColor",
        "red",
        "red",
        "color(display-p3 0.1 0.5 1)",
        "black",
        "#123",
        "blue",
        "green",
        "transparent",
        "#004488",
        "red",
        "black",
        "invalid",
        "currentColor",
        "color(display-p3 0.1 0.5 1)",
        "gray",
        "blue",
        "transparent",
        "red",
    ]
    .into_iter()
    .cycle()
    .take(1000)
    {
        let mut expected = [0.; 4];
        let mut buf = [0; 256];
        let tag =
            ffi::canvas_parse_color(key.as_bytes(), true, false, &mut expected, &mut buf).unwrap();
        let mut rgba = [0.; 4];
        let mut css = [0; 256];
        pool.resize(pool.len() + key.len() + 256, 0);
        let actual = ffi::canvas_cached_color(
            key.as_bytes(),
            true,
            &mut rows,
            &mut pool,
            &mut size,
            &mut rgba,
            &mut css,
        )
        .unwrap();
        pool.truncate(size[0] as usize);
        assert_eq!(actual, tag);
        assert_eq!(rgba.map(f64::to_bits), expected.map(f64::to_bits));
        assert_eq!(&css[..(tag >> 32) as usize], &buf[..(tag >> 32) as usize]);
        if matches!(tag as u32, 1 | 2) && !keys.contains(&key) {
            if keys.len() == 8 {
                keys.pop_front();
            }
            keys.push_back(key);
        }
        let mut used = 0;
        for (r, k) in rows.iter().zip(&keys) {
            assert_eq!(r.start as usize, used);
            assert_eq!(&pool[used..used + r.key as usize], k.as_bytes());
            used += (r.key + r.css) as usize;
        }
        assert_eq!(used, pool.len());
    }
    let mut malformed = [ffi::canvas_Swatch::default(); 8];
    let mut exact = [0; 3];
    let mut rgba = [0.; 4];
    let mut css = [0; 256];
    assert!(ffi::canvas_cached_color(
        b"red",
        false,
        &mut malformed,
        &mut exact,
        &mut [0; 2],
        &mut rgba,
        &mut css
    )
    .is_err());
    for _ in 0..2 {
        assert_eq!(
            ffi::canvas_cached_color(
                b"red",
                false,
                &mut malformed,
                &mut exact,
                &mut size,
                &mut rgba,
                &mut css
            )
            .unwrap(),
            1
        );
    }
    // The last CSS byte fits exactly, both in the pool and the caller buffer.
    let mut wide = [0; 259];
    wide[..3].copy_from_slice(b"red");
    malformed[0].css = 256;
    assert_eq!(
        ffi::canvas_cached_color(
            b"red",
            false,
            &mut malformed,
            &mut wide,
            &mut size,
            &mut rgba,
            &mut css
        )
        .unwrap(),
        (256u64 << 32) | 2
    );
    malformed[0].css = 0;
    // Leave space for insertion so a missed malformed-row guard cannot
    // return the same status through the short-storage branch.
    malformed[0].start = 1;
    assert_eq!(
        ffi::canvas_cached_color(
            b"red",
            false,
            &mut malformed,
            &mut wide,
            &mut size,
            &mut rgba,
            &mut css
        )
        .unwrap(),
        4
    );
    println!("1000 cache steps");
}
