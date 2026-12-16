include!("unit/unit.rs");
fn main() {
    let mut s = host::Session::new(2).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
    for tag in [1, 4, 2] {
        assert_eq!(
            s.collect(1, b"", b"", 0, 0, 7, tag, &[0; 10], 0, 0, 0, 0, 0)
                .unwrap(),
            0
        );
    }
    assert_eq!(
        s.collect(1, b"", b"", 0, 0, 9, 3, &[0; 10], 0, 0, 0, 0, 0)
            .unwrap(),
        0
    );
    assert_eq!(
        s.collect(1, b"", b"", 0, 0, 9, 1, &[0; 10], 13, 5, 0, 0, 0)
            .unwrap(),
        3
    );
    assert_eq!(
        s.collect(1, b"", b"", 0, 0, 9, 4, &[0; 10], 14, 0, 0, 0, 0)
            .unwrap(),
        3
    );
    assert_eq!(
        s.collect(1, b"", b"", 0, 0, 9, 4, &[0; 9], 0, 0, 0, 0, 0)
            .unwrap(),
        3
    );
    assert_eq!(
        s.collect(1, b"", b"", 0, 1, 9, 1, &[0; 10], 0, 0, 0, 0, 0)
            .unwrap(),
        1
    );
    assert_eq!(
        s.collect(1, b"", b"x", 0, 0, 9, 0, &[0; 10], 0, 0, 0, 1, 0)
            .unwrap(),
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
            &[13, 14, 15, 16, 17, 18, 1, 0, 0, 0],
            10,
            52,
            0,
            0,
            0
        )
        .unwrap(),
        0
    );
    let mut dst = [0; 20];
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
        s.collect(
            0,
            b"ab",
            b"ab",
            0,
            2,
            (1 << 40) + 7,
            0,
            &[0; 10],
            0,
            0,
            2,
            2,
            0
        )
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
            s.collect(0, b"", b"", 0, 0, 0, 0, &[0; 10], 0, 0, 0, 0, 0)
                .unwrap(),
            3
        );
        assert!(!s.stage(0, 0, 2, 1).unwrap());
        assert_eq!(s.window(0, 0, 0, next, next, &mut dst).unwrap(), 1);
        assert_eq!(dst[1] as u64, next);
        assert!(s.finish(0, k % 2 != 0).unwrap());
        assert!(!s.finish(0, false).unwrap());
        assert_eq!(s.window(0, 0, 0, 5, 5, &mut dst).unwrap(), 1);
        assert_eq!(dst[1] as u64, old + k % 2);
    }

    let limit = 1u64 << 32;
    let at = limit + 17;
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut fields = [0; 10];
    fields[5] = u32::MAX;
    fields[8] = 42;
    fields[9] = u32::MAX - 3;
    assert_eq!(
        s.collect(0, b"", b"", 1, 1, 1, 1, &fields, 0, 0, 2, 0, 0xbf)
            .unwrap(),
        1
    );
    assert_eq!(
        s.collect(0, b"", b"", 2, 1, 1, 1, &fields, 0, 0, 2, 0, 0)
            .unwrap(),
        1
    );
    assert_eq!(
        s.collect(0, &[0x80], b"", 0, 1, 1, 1, &fields, 0, 0, 2, 0, 0)
            .unwrap(),
        1
    );
    assert_eq!(
        s.collect(0, b"a", b"a", 0, 1, 3, 0, &fields, 0, 0, at, 1, 0)
            .unwrap(),
        0
    );
    assert_eq!(
        s.collect(0, b"", b"", at, at, 29, 1, &fields, 11, 0, at, 0, 0)
            .unwrap(),
        0
    );
    assert_eq!(
        s.collect(0, b"", b"", at, at, 17, 2, &fields, 0, 0, at, 0, 0)
            .unwrap(),
        0
    );
    assert_eq!(s.window(0, 0, 0, at, at, &mut dst).unwrap(), 1);
    assert_eq!(s.window(0, 1, 0, at, at, &mut dst).unwrap(), 2);
    assert_eq!((dst[0], dst[18], dst[1], dst[19]), (17, 1, 17, 1));
    assert_eq!((dst[10], dst[16], dst[17]), (u32::MAX, 42, u32::MAX - 3));
    assert!(s.stage(0, at, at, limit).unwrap());
    assert_eq!(
        s.window(0, 2, 0, at + limit, at + limit, &mut dst).unwrap(),
        3
    );
    assert_eq!(
        (dst[0], dst[18], dst[1], dst[19], dst[2]),
        (17, 1, 17, 2, 29)
    );
    assert_eq!(
        s.window(0, 3, at, at + limit, at + limit, &mut dst)
            .unwrap(),
        4
    );
    assert_eq!((dst[0], dst[18], dst[3]), (0, 1, 2));
    assert_eq!(s.window(0, 4, 0, at, at, &mut dst).unwrap(), 0);
    assert!(s.finish(0, true).unwrap());
    assert!(s.stage(0, 0, at + limit, 1).unwrap());
    assert_eq!(s.window(0, 0, 0, 1, 1, &mut dst).unwrap(), 1);
    assert_eq!((dst[0], dst[1], dst[18], dst[19]), (0, 1, 0, 0));
    assert!(s.finish(0, false).unwrap());
    assert_eq!(s.window(0, 4, at, 0, at, &mut dst).unwrap(), -1);
    assert_eq!(s.window(0, 5, at, at, at, &mut dst).unwrap(), -1);
    assert_eq!(s.window(0, 1, 0, at, at - 1, &mut dst).unwrap(), -1);
    assert!(!s.stage(0, u64::MAX, u64::MAX, 1).unwrap());
    assert!(!s.stage(0, 1, 1, u64::MAX).unwrap());
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let lobster = "🦞".as_bytes();
    assert_eq!(
        s.collect(
            0,
            &lobster[..1],
            &lobster[..1],
            at,
            at + 4,
            0,
            0,
            &fields,
            0,
            0,
            at + 4,
            4,
            0
        )
        .unwrap(),
        4
    );
    assert!(!s.stage(0, 0, 0, 1).unwrap());
    assert_eq!(
        s.collect(
            0,
            &lobster[1..],
            &lobster[1..],
            at,
            at + 4,
            0,
            0,
            &fields,
            0,
            0,
            at + 4,
            4,
            0
        )
        .unwrap(),
        0
    );
    assert_eq!(s.window(0, 0, 0, at + 4, at + 4, &mut dst).unwrap(), 1);
    assert_eq!((dst[0], dst[1], dst[18], dst[19]), (17, 21, 1, 1));
    assert!(s.stage(0, at, at + 4, limit).unwrap());
    assert!(s.finish(0, true).unwrap());
    assert!(s.stage(0, at, at + limit, 0).unwrap());
    assert!(s.finish(0, true).unwrap());
    assert_eq!(s.window(0, 0, 0, at, at, &mut dst).unwrap(), 0);

    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let m = limit - 1;
    assert_eq!(
        s.collect(0, b"xy", b"xy", m - 2, m, 11, 0, &fields, 0, 0, m, 2, 0)
            .unwrap(),
        0
    );
    assert!(s.stage(0, 0, 0, 3).unwrap());
    assert_eq!(s.window(0, 0, m - 2, m + 3, m + 3, &mut dst).unwrap(), 2);
    assert_eq!((dst[0], dst[1], dst[2]), (3, 5, 11));
    assert!(s.finish(0, true).unwrap());
    assert!(s.stage(0, 0, 3, 0).unwrap());
    assert_eq!(s.window(0, 0, 0, m, m, &mut dst).unwrap(), 1);
    assert_eq!((dst[0], dst[1], dst[2]), (u32::MAX - 2, u32::MAX, 11));
    assert!(s.finish(0, true).unwrap());
    assert!(s.stage(0, 1, 1, 1).unwrap());
    assert!(s.finish(0, false).unwrap());
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    assert_eq!(
        s.collect(0, b"x", b"y", 0, 1, 1, 0, &fields, 0, 0, 1, 1, 0)
            .unwrap(),
        2
    );
    assert_eq!(
        s.collect(0, b"x", b"xy", 0, 1, 1, 0, &fields, 0, 0, 1, 1, 0)
            .unwrap(),
        2
    );
    assert_eq!(
        s.collect(0, b"x", b"x", 0, 1, 1, 0, &fields, 0, 0, 1, 1, 0)
            .unwrap(),
        0
    );
    assert_eq!(
        s.collect(0, b"x", b"x", 0, 1, 1, 0, &fields, 0, 0, 1, 2, 0)
            .unwrap(),
        2
    );
    assert_eq!(
        s.collect(0, b"", b"", 0, 1, 1, 0, &fields, 0, 0, 1, 1, 0)
            .unwrap(),
        1
    );
    assert_eq!(
        s.collect(0, b"x", b"x", 1, 1, 1, 0, &fields, 0, 0, 1, 0, 0)
            .unwrap(),
        3
    );
    assert_eq!(
        s.collect(0, b"", b"", 0, 0, 1, 1, &fields, 8, 0, 0, 0, 0)
            .unwrap(),
        0
    );
    assert_eq!(
        s.collect(0, b"", b"", 0, 0, 1, 1, &fields, 7, 0, 0, 0, 0)
            .unwrap(),
        0
    );
}
