// Linked against the owners from this build, including in a mutation copy.
mod spans;
mod writes;
fn main() {
    let mut spans = spans::host::Session::new(1).unwrap();
    spans.create(0).unwrap();
    assert!(spans.add(0, b"p", b"b", b"d").unwrap());
    assert!(!spans.contains(0, b"p", b"a").unwrap());
    assert!(spans.contains(0, b"p", b"b").unwrap());
    assert!(!spans.contains(0, b"p", b"d").unwrap());
    assert!(spans.intersects(0, b"p", b"a", b"c").unwrap());
    assert!(!spans.intersects(0, b"p", b"a", b"b").unwrap());
    let mut w = writes::host::Session::new(1).unwrap();
    w.create(0).unwrap();
    assert_eq!(w.payload(0, 1).unwrap(), 0);
    assert!(w.begin(0, true, 16).unwrap());
    assert_eq!(w.payload(0, 16).unwrap(), 0);
    assert_eq!(w.payload(0, 17).unwrap(), 2);
    assert_eq!((w.actual(0).unwrap(), w.bound(0).unwrap()), (17, 16));
    assert_eq!(w.write(0, b"k", b"abc", false, false).unwrap(), 0);
    assert!(!w.begin(0, true, 8).unwrap());
    assert_eq!(w.check(0, 16, true).unwrap(), 0);
    assert_eq!(w.check(0, 15, true).unwrap(), 2);
    assert_eq!(w.actual(0).unwrap(), 16);
    assert!(w.forget(0, b"k").unwrap());
    assert!(w.begin(0, false, 0).unwrap());
    assert_eq!(w.payload(0, 17).unwrap(), 0);
    assert!(w.carry(0, 19).unwrap());
    assert_eq!(w.debt(0).unwrap(), 19);
    assert_eq!(w.check(0, 18, false).unwrap(), 2);
    assert_eq!((w.actual(0).unwrap(), w.bound(0).unwrap()), (19, 18));
    assert_eq!(w.check(0, 19, false).unwrap(), 0);
    assert!(!w.carry(0, u64::MAX - 18).unwrap());
    assert!(w.carry(0, u64::MAX - 19).unwrap());
    assert_eq!(w.debt(0).unwrap(), u64::MAX);
}
