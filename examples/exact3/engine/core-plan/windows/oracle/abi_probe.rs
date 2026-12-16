include!("abi/windows.rs");
fn main() {
    let mut dst = [0; 4];
    assert_eq!(cp_windows_next(u32::MAX), Ok(1));
    assert_eq!(cp_windows_budget(&mut dst, 1, 8), Ok(0));
    assert_eq!(dst[1], 8);
    assert!(cp_windows_below(b"a", b"a/b").unwrap());
    assert_eq!(cp_windows_slot_key(1), Ok(1 << 32));
    assert!(cp_forest_prepare_turn(false, false, false, false, true).unwrap());
    assert_eq!(cp_forest_subscribe(false, true, true), Ok(1));
    assert!(cp_forest_empty(false, false, false, false, false).unwrap());
    assert!(cp_windows_refreshes(2).unwrap());
    assert_eq!(
        cp_list_enclosing_change(true, true, false, false, &[]),
        Ok(3)
    );
    let mut dirty = [0; 2];
    assert_eq!(cp_list_invalidate(&[5, 1, 6, 0], &[], &mut dirty), Ok(1));
    assert_eq!(dirty[0], 5);
    assert!(cp_windows_charge(1, 2, 3, &mut dst).unwrap());
    assert_eq!(cp_list_prepare(2, false, false, false, false), Ok(21));
    assert_eq!(cp_windows_row(2, 1, 0, 2, 1, 1), Ok(3 << 32 | 1));
    assert_eq!(cp_windows_run(3, 4, 0, 0, 3, 0, 0), Ok(1));
    assert!(cp_session_shown_target(1, 1).unwrap());
    assert_eq!(cp_windows_changed(&[2], true, 2), Ok(2));
    assert!(cp_windows_input(false, true, false, false).unwrap());
    assert!(cp_windows_allowance(2, 2, false, &mut dst).unwrap());
    assert_eq!(cp_list_render(&[1], &[2], &mut dirty), Ok((2 << 32) | 2));
    let mut text = [0; 32];
    let mut words = [0; 34];
    assert_eq!(
        cp_windows_view(false, 0, 1, 0, 0, &mut words, &mut text),
        Ok(0)
    );
    assert_eq!(words[3], 10);
    assert_eq!(cp_windows_key(true, 10, b"", &mut text), Ok(6));
    assert_eq!(&text[..6], b"gap/10");
    assert_eq!(cp_windows_physical(10., 2., 3., 8.), Ok(7.));
    assert_eq!(cp_windows_width(20., 1., 2.), Ok(17.));
    assert_eq!(
        cp_windows_seek_target(20., 2., 8., 4., 18., 99., 3),
        Ok(16.)
    );
    assert_eq!(
        cp_windows_lead(2, 30., 100., 5., 800., 1., 2., &mut dst),
        Ok(1)
    );
    assert_eq!(cp_windows_trim(8, 5, 5, 0, 0, 0), Ok(1));
    assert_eq!(cp_windows_cut(&mut [0, 2], 1, 5), Ok((1 << 32) | 3));
    assert_eq!(
        cp_window_feedback(3, true, true, true, true, true, 1., 2., 3., 4., 2., 4., &mut dst),
        Ok(22)
    );
    let mut leads = [1.0f64.to_bits(); 2];
    assert_eq!(
        cp_windows_scroll(0., 100., 1000., 5., 5., 1., 1., 0, 100, 200, 0, 0., 0., &mut leads),
        Ok(2)
    );
}
