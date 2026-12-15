include!(concat!(env!("TMPDIR"), "/skip_bindings.rs"));
fn main() {
    let mut d = [0; 2048];
    let mut words = [0; 2];
    assert!(web_hooks_actions(2).unwrap());
    assert!(web_hooks_ordered(10).unwrap());
    assert_eq!(web_hooks_parts(b"x", &[], &mut d).unwrap(), 1);
    assert_eq!(web_hooks_owned(b".value", true, &mut d).unwrap(), 17);
    assert!(web_hooks_payload(1, b"", false, &mut d).unwrap() > 0);
    assert!(web_hooks_remove(b"", &mut d).unwrap() > 0);
    assert_eq!(web_hooks_defaults().unwrap(), 3);
    assert!(web_hooks_literal(0, false, &mut d).unwrap() > 0);
    assert!(web_hooks_runtime(0, b"", b"", b"", b"", b"", b"", b"", b"", b"", &mut d).unwrap() > 0);
    assert!(web_hooks_error(b"visit", &mut d).unwrap() > 0);
    assert!(web_hooks_early(513).unwrap());
    assert_eq!(web_hooks_dispatch(1).unwrap(), 1);
    assert!(web_hooks_restores(1 << 25).unwrap());
    assert_eq!(web_hooks_row_kind(false, true).unwrap(), 2);
    assert!(web_hooks_readonly(true, true, false, false, true, false).unwrap());
    assert!(web_hooks_retain_focus(&[3]).unwrap());
    assert_eq!(web_control_hooks(1, &[], &mut words).unwrap(), 2);
    assert_eq!(
        web_control_emit(0, 0, 0, b"<", b"", &[], &mut d).unwrap(),
        4
    );
    assert_eq!(
        web_hooks_initial(true, false, false, false, false, false, false, false, &[]).unwrap(),
        1
    );
    assert_eq!(web_hooks_type(b"select").unwrap(), 32768);
    assert!(web_hooks_slider(b"exact-slider-fill").unwrap());
    assert_eq!(web_hooks_events_word(&[1]).unwrap(), 128);
    assert_eq!(web_hooks_gestures(true, &[0], &mut d).unwrap(), 4);
    assert_eq!(
        web_hooks_activate(true, true, false, 0, b"", b"x", &mut d).unwrap(),
        1
    );
    assert!(web_hooks_writer(6, 0, 0).unwrap());
    assert!(web_hooks_row_flags(1, 0).unwrap() > 0);
    assert_eq!(web_hooks_rows(0, 5, 7, b"x", &mut d).unwrap(), 1);
    let mut meta = [0; 13];
    assert_eq!(
        web_hooks_project(
            8,
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[0],
            &mut [0; 3],
            &mut d
        )
        .unwrap(),
        15
    );
    assert!(web_hooks_action(2, false, false, &[1], &mut d).unwrap() > 0);
    assert_eq!(
        web_hooks_patch(true, true, true, 0, 0, b"x", &mut [], &mut meta, &mut d).unwrap(),
        1
    );
    assert!(web_hooks_row_batch(0, 5, 0, b"end", &mut meta, &mut d).unwrap() > 0);
}
