    // All shared borrows point directly at a field unless the name includes
    // "copy". Compare every result, including the Rust ABI control.
    unsafe extern "C" {
        fn matched_empty(xs: &[u64; 4]) -> u64;
    }
    fn matched(r: &Row) -> u64 {
        // Separately compiled Rust and identical array type on both sides.
        unsafe { matched_empty(r) }
    }
    let expected = cargo.iter().flatten().filter(|r| r.is_empty()).count() as u64;
    for (a, b) in groups.iter().flatten().zip(cargo.iter().flatten()) {
        let xs = a.borrowed();
        assert_eq!(*xs, b.words());
        assert_eq!(a as *const _ as usize, xs.as_ptr() as usize);
        let want = u64::from(b.is_empty());
        assert_eq!(fast::fixed_4_cleared(xs), want);
        assert_eq!(matched(xs), want);
        assert_eq!(fast::value_cleared(xs).unwrap(), want);
    }
    macro_rules! scan {
        ($f:expr) => { &mut || black_box(&groups).iter().flatten().map($f).sum() };
    }
    run(
        trial, app, "queries", 64, expected,
        &mut [
            ("fixed", scan!(|r| fast::fixed_4_cleared(r.borrowed()))),
            ("checked", scan!(|r| fast::value_cleared(r.borrowed()).unwrap())),
            ("fixed_copy", scan!(|r| fast::fixed_4_cleared(&r.words()))),
            ("checked_copy", scan!(|r| fast::value_cleared(&r.words()).unwrap())),
            ("matched", scan!(|r| matched(r.borrowed()))),
            ("matched_copy", scan!(|r| matched(&r.words()))),
            ("inline", scan!(|r| u64::from(r.is_empty()))),
            ("ship", &mut || black_box(&cargo).iter().flatten()
                .map(|r| u64::from(r.is_empty())).sum()),
        ],
    );
    let data = || black_box(bytes);
