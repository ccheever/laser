fn main() {
    let mut staged = KsRoles {
        first: 1,
        count: 1,
        kept: 1,
        generation: 0,
    };
    assert_eq!(ks_roles_mark(&staged, &mut [2]).unwrap().first, u32::MAX);
    staged.first = 0;
    for (first, count) in [(1, 1), (0, 2), (0, 0)] {
        let mark = KsWideMark { first, count };
        let state = ks_roles_commit(
            &staged,
            mark,
            4,
            &mut KsHolder::default(),
            &mut KsKeep::default(),
        )
        .unwrap();
        assert_eq!(state.first, u32::MAX);
    }
    let short = ks_roles_order(&[], &[], 21, 9, true, &mut [0], &mut []).unwrap();
    assert_eq!(short, u32::MAX);
    let log = |end, bytes| {
        ks_roles_diagnostic(
            &mut [0],
            &mut [end, 0],
            &mut [1, 2],
            0,
            1,
            bytes,
            b"",
            3,
            4,
            true,
            false,
            &mut [0; 160],
            &mut [],
        )
        .unwrap()
    };
    assert_eq!(log(0, 0).sites, 1);
    assert_eq!(log(1, 0).sites, u32::MAX);
    assert_eq!(
        ks_roles_diagnostic(
            &mut [0],
            &mut [1, 0, 1],
            &mut [1],
            0,
            3,
            1,
            b"",
            2,
            4,
            true,
            false,
            &mut [0; 160],
            &mut []
        )
        .unwrap()
        .sites,
        u32::MAX
    );
}
