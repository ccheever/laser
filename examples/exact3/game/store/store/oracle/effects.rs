// Additional public observations for selected adapter return values.
// The harness prepends the component definitions from tests/store.rs.
#[test]
fn mask() {
    let mut s = store(64);
    let a = s.spawn(Place(1));
    let b = s.spawn(Place(2));
    assert_eq!(s.remove::<Place>(b), Some(Place(2)));
    assert_eq!(*s.require::<Place>(a), Place(1));
}

#[test]
fn unique() {
    let mut s = store(64);
    let a = s.spawn(Place(1));
    drop(s.capture());
    let copies = s.pages_copied();
    s.require_mut::<Place>(a).0 = 2;
    assert_eq!(s.pages_copied(), copies);
}

#[test]
fn window() {
    let mut s = store(64);
    let a = s.spawn(Place(1));
    let b = s.spawn(Place(2));
    let start = s.revision();
    s.require_mut::<Place>(a).0 = 3;
    s.close_marks();
    s.require_mut::<Place>(b).0 = 4;
    assert_eq!(s.changed::<Place>(start).collect::<Vec<_>>(), [a, b]);
}
