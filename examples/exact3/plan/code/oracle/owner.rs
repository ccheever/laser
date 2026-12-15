// Exercise refusal and retry at the generated session boundary.
include!(env!("PLAN_OWNER"));
fn main() {
    let mut s = host::Session::new(3).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
    s.create(2).unwrap();
    assert!(!s.op(2, 0, 61, 0, 0, 0, 0, 0, 0).unwrap());
    assert!(!s.op(2, 1, 4, 0, 0, 0, 0, 0, 0).unwrap());
    assert!(!s.each(2, 29, 0).unwrap());
    assert!(s.each(2, 48, 0).unwrap());
    assert!(s.each(2, 49, 0).unwrap());
    assert_eq!(s.label(2).unwrap(), 0);
    assert!(s.branch(2, 31, 0).unwrap());
    assert!(s.place(2, 0).unwrap());
    let mut bytes = [0; 16];
    assert!(s.finish(2, &mut bytes).unwrap());
    assert_eq!(
        bytes,
        [48, 15, 0, 0, 0, 49, 15, 0, 0, 0, 31, 15, 0, 0, 0, 40]
    );
    assert_eq!(s.placed(0, 0).unwrap(), 2);
    assert!(!s.place(0, 0).unwrap());
    let other = s.label(0).unwrap();
    let end = s.label(0).unwrap();
    assert_eq!(s.placed(0, other).unwrap(), 0);
    assert!(!s.op(0, 4, 4, 0, 0, 0, 0, 0, 0).unwrap());
    assert!(!s.op(0, u64::MAX, 4, 0, 0, 0, 0, 0, 0).unwrap());
    assert!(!s.op(0, 1, 0, 1, 0, 0, 0, 0, 0).unwrap());
    assert!(!s.each(0, 29, end).unwrap());
    for byte in [28, 32, 48, 49] {
        assert!(!s.branch(0, byte, other).unwrap());
    }
    assert_eq!(s.position(0).unwrap(), 0);
    assert!(s.emit_bool(0, false).unwrap());
    assert!(!s.adopt(0, &[1]).unwrap());
    assert!(s.branch(0, 30, other).unwrap());
    assert!(s.emit_number(0, 1f64.to_bits()).unwrap());
    assert!(s.branch(0, 29, end).unwrap());
    assert!(s.place(0, other).unwrap());
    assert_eq!(s.placed(0, other).unwrap(), 1);
    assert!(s.emit_number(0, 2f64.to_bits()).unwrap());
    let mut out = [99; 31];
    assert!(!s.finish(0, &mut out).unwrap());
    assert!(s.place(0, end).unwrap());
    assert!(!s.finish(0, &mut out[..30]).unwrap());
    assert_eq!(out, [99; 31]);
    assert!(s.finish(0, &mut out).unwrap());
    assert_eq!(&out, include_bytes!("vectors/forward.bin"));
    assert!(!s.adopt(0, &[1]).unwrap());
    assert!(!s.finish(0, &mut out).unwrap());
    assert_eq!(s.label(0).unwrap(), u32::MAX);
    assert!(!s.place(0, end).unwrap());
    assert!(s.adopt(1, &[4]).unwrap());
    assert!(s.branch(1, 31, 0).unwrap());
    assert_eq!(s.label(1).unwrap(), 0);
    assert!(s.each(1, 48, 0).unwrap());
    assert!(s.each(1, 49, 0).unwrap());
    assert!(s.place(1, 0).unwrap());
    assert!(s.op(1, 3, 41, 7, 5, 2, 3, 4, 5).unwrap());
    let mut out = [0; 28];
    assert!(s.finish(1, &mut out).unwrap());
    assert_eq!(
        out,
        [
            4, 31, 16, 0, 0, 0, 48, 16, 0, 0, 0, 49, 16, 0, 0, 0, 41, 3, 0, 0, 0, 4, 0, 0, 0, 5, 0,
            40
        ]
    );
}
