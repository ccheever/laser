include!("unit/unit.rs");
fn main() {
    let mut s = host::Session::new(2).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
    for tag in [1, 4, 2] {
        assert_eq!(
            s.collect(1, b"", b"", 0, 0, 7, tag, &[0; 8], 0, 0).unwrap(),
            0
        );
    }
    assert_eq!(
        s.collect(1, b"", b"", 0, 0, 9, 3, &[0; 8], 0, 0).unwrap(),
        0
    );
    assert_eq!(
        s.collect(1, b"", b"", 0, 0, 9, 1, &[0; 8], 13, 5).unwrap(),
        3
    );
    assert_eq!(
        s.collect(1, b"", b"", 0, 0, 9, 4, &[0; 8], 14, 0).unwrap(),
        3
    );
    assert_eq!(
        s.collect(1, b"", b"", 0, 0, 9, 4, &[0; 7], 0, 0).unwrap(),
        3
    );
    assert_eq!(
        s.collect(1, b"", b"", 0, 1, 9, 1, &[0; 8], 0, 0).unwrap(),
        1
    );
    assert_eq!(
        s.collect(1, b"", b"x", 0, 0, 9, 0, &[0; 8], 0, 0).unwrap(),
        2
    );
    assert_eq!(
        s.collect(
            1,
            b"",
            b"",
            0,
            0,
            9,
            4,
            &[13, 14, 15, 16, 17, 18, 1, 0],
            10,
            52
        )
        .unwrap(),
        0
    );
    let mut dst = [0; 16];
    assert_eq!(s.window(1, 3, 0, 0, 0, &mut dst).unwrap(), 4);
    assert_eq!(&dst[5..12], &[13, 14, 15, 16, 17, 18, 1]);
    assert_eq!(&dst[13..15], &[10, 52]);
    assert_eq!(s.window(1, 4, 0, 0, 0, &mut dst).unwrap(), 0);
    assert_eq!(s.window(1, 0, 0, 0, 0, &mut dst).unwrap(), 1);
    assert_eq!(dst[3], 1);
    assert_eq!(s.window(1, 1, 0, 0, 0, &mut dst).unwrap(), 2);
    assert_eq!(dst[3], 4);
    assert_eq!(s.window(0, 0, 0, 0, 0, &mut [0; 15]).unwrap(), -1);
    assert!(!s.finish(0, true).unwrap());
    assert_eq!(
        s.collect(0, b"ab", b"ab", 0, 2, (1 << 40) + 7, 0, &[0; 8], 0, 0)
            .unwrap(),
        0
    );
    assert_eq!(s.window(0, 0, 0, 2, 2, &mut dst).unwrap(), 1);
    assert_eq!((dst[2], dst[15]), (7, 256));
    assert!(!s.stage(0, 2, 1, 1).unwrap());
    for k in 0..6 {
        let old = 2 + k / 2;
        let next = old + 1;
        assert!(s.stage(0, 0, old, next).unwrap());
        assert_eq!(
            s.collect(0, b"", b"", 0, 0, 0, 0, &[0; 8], 0, 0).unwrap(),
            3
        );
        assert!(!s.stage(0, 0, 2, 1).unwrap());
        assert_eq!(s.window(0, 0, 0, next, next, &mut dst).unwrap(), 1);
        assert_eq!(dst[1], next);
        assert!(s.finish(0, k % 2 != 0).unwrap());
        assert!(!s.finish(0, false).unwrap());
        assert_eq!(s.window(0, 0, 0, 5, 5, &mut dst).unwrap(), 1);
        assert_eq!(dst[1], old + k % 2);
    }
}
