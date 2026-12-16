use style as k;
fn main() {
    let mut frames = [k::KsProfileFrame::default(); 2];
    let mut cursors = [0; 3];
    let guard = style::ks_scope_open(7, b"", b"", &[], &mut cursors, &mut frames, &mut [], &mut []).unwrap();
    assert_eq!((guard.previous, guard.thread, cursors), (0, 7, [1, 0, 0]));
}
