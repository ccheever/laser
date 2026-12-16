include!("unit/unit.rs");
fn main() {
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut dst = [77; 16];
    assert_eq!(s.window(0, 0, 0, 0, 0, &mut dst).unwrap(), 0);
    assert_eq!(dst, [77; 16]);
    assert!(s.stage(0, 0, 0, 1).unwrap());
    assert_eq!(s.window(0, 0, 0, 1, 1, &mut dst).unwrap(), 1);
    assert_eq!(dst[2], 0);
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    assert_eq!(
        s.collect(0, b"", b"", 0, 0, 7, 1, &[0; 8], 13, 4).unwrap(),
        0
    );
    assert_eq!(s.window(0, 0, 0, 0, 0, &mut dst).unwrap(), 1);
    assert_eq!(&dst[13..15], &[13, 4]);
    assert_eq!(
        s.collect(
            0,
            b"",
            b"x",
            0,
            0,
            7,
            8,
            &[0x2069, 0, 0, 0, 0, 0, 0, 0],
            0,
            0
        )
        .unwrap(),
        0
    );
    assert_eq!(s.window(0, 1, 0, 0, 0, &mut dst).unwrap(), 2);
    assert_eq!(dst[5], 0x2069);
}
