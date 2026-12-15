// The same session with eight bytes of text and two argument handles.
#[allow(dead_code)]
mod k {
    include!(env!("K_ABI"));
}
fn main() {
    let mut s = k::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    assert!(s.configure(0, &[0; 7], b"", b"", 0).unwrap());
    assert!(s.init(0, true).unwrap());
    assert!(!s.signature(0, b"abcd", &[1, 2, 3], 0).unwrap());
    assert!(!s.signature(0, b"excessive", &[], 0).unwrap());
    assert_eq!(s.find(0, b"abcd").unwrap(), u32::MAX);
    assert!(s.signature(0, b"abcde", &[7, 9], 11).unwrap());
    let mut args = [0; 2];
    assert_eq!(s.shapes(0, 0, &mut args).unwrap(), 11);
    assert_eq!(args, [7, 9]);
    assert_eq!(s.step(0, 0, b"", 0, false, 0, 0).unwrap(), 5);
    assert!(!s.publish(0, b"a", b"bcd", b"", 0).unwrap());
    assert_eq!(s.records(0).unwrap(), 0);
    assert!(s.publish(0, b"a", b"bc", b"", 0).unwrap());
    let mut text = [0; 3];
    assert!(s.text(0, 0, &mut text).unwrap());
    assert_eq!(&text, b"abc");
}
