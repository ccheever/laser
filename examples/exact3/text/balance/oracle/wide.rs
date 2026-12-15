use exact_layout::LayoutUnit;
use exact_text_balance::select;
#[test]
fn skipped_full_width() {
    for n in [1usize << 32, (1usize << 32) + 1] {
        let ends = [n - 1];
        assert_eq!(
            select(n, &ends, LayoutUnit::ZERO, 0, &mut |_, _| panic!(
                "skipped search measured"
            )),
            ends
        );
    }
}

#[test]
fn refuse_active_storage_beyond_abi() {
    use exact_text_balance::Balance;
    assert!(Balance::try_new(1usize << 32, &[(1usize << 32) - 1], LayoutUnit::ZERO, 1).is_err());
    assert!(Balance::try_new(2_000_000_000, &[1, 2, 1_999_999_999], LayoutUnit::ZERO, 3).is_err());
}

// Supplemental integration test. The original trait tests drive the
// callback path. Also run the synchronous K helpers in this workspace.
#[test]
fn synchronous() {
    use laser_balance as k;
    let mut table = [0.; 25];
    table[2] = 3.;
    table[14] = 3.;
    for (w, mode) in [(&table[..], true), (&[0., 1., 3., 4., 6.][..], false)] {
        let (mut words, mut costs, mut ends) = ([0; 8], [0.; 6], [77; 2]);
        let job = k::balance_new(5, &[3, 4], 192, 2, &mut words, &mut costs).unwrap();
        let job = k::balance_poll(&job, 1, 0, w, mode, &mut words, &mut costs, &mut ends).unwrap();
        assert_eq!((job.status, ends), (0, [2, 4]));
        ends.fill(77);
        let status = k::balance_select(
            5,
            &[3, 4],
            192,
            2,
            w,
            mode,
            &mut words,
            &mut costs,
            &mut ends,
        )
        .unwrap();
        assert_eq!((status, ends), (0, [2, 4]));
    }
}
