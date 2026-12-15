pub(super) fn lo_membership_compare() -> usize {
    use std::os::unix::ffi::OsStrExt;
    let mut seed = 0x9baef112u64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 33)
    };
    let rows = lo_workspace_samples();
    for _ in 0..1_000_000 {
        let (scope, args, answer) = &rows[draw() as usize % rows.len()];
        let (_, more, extra) = &rows[draw() as usize % rows.len()];
        let mut words = args.iter().map(String::as_str).collect::<Vec<_>>();
        let count = draw() as usize % (more.len() + 1);
        words.extend(more.iter().take(count).map(String::as_str));
        let path = if draw() % 3 == 0 { extra } else { answer };
        let (mut org, mut port) = (None, None);
        let (mut before, mut after) = (None, None);
        let expected = scope.lo_stock_workspace(
            &words,
            |s| {
                before = Some(s.to_string());
                relative_manifest(s)
            },
            |p| {
                org = Some(p.as_os_str().as_bytes().to_vec());
                path.clone()
            },
        );
        let got = scope.lo_membership(
            &words,
            |s| {
                after = Some(s.to_string());
                relative_manifest(s)
            },
            |p| {
                port = Some(p.as_os_str().as_bytes().to_vec());
                path.clone()
            },
        );
        assert_eq!((expected, before, org), (got, after, port));
    }
    1_000_000
}
