include!("store/store.rs");
fn main() {
    let mut s = host::Session::new(2).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
    let mut image = [0; 352];
    let mut dst = [0; 18];
    let mut meta = [0; 7];
    assert!(s.publish(1, &mut []).unwrap());
    assert!(s.frame_runs(1, &mut []).unwrap());
    let raw = include_bytes!("boundary.bin");
    let row = |k: usize| -> [u32; 32] {
        std::array::from_fn(|i| {
            let start = 128 * k + 4 * i;
            u32::from_le_bytes(raw[start..start + 4].try_into().unwrap())
        })
    };
    if std::env::args().nth(1).as_deref() == Some("limited") {
        assert!(!s.create_history(0, 6, 2, 0, 0, &mut image).unwrap());
        assert_eq!(image, [0; 352]);
        assert!(s.copy_history(0, &[]).unwrap());
        let mut trail = [0; 80];
        assert!(s
            .create_history(0, 0, 0, 2, 1.0_f32.to_bits(), &mut trail)
            .unwrap());
        assert_eq!(trail[0], 2);
        for k in [0, 2] {
            assert_eq!(
                s.append_row(1, &mut row(k), 60, 11, true, false, &mut meta)
                    .unwrap(),
                0
            );
        }
        assert_eq!(
            s.append_row(1, &mut row(0), 60, 11, true, false, &mut meta)
                .unwrap(),
            99
        );
        assert!(s.lookup(1, 0, false).unwrap());
        assert!(s.lookup(1, 1, true).unwrap());
        assert!(!s.lookup(1, 2, false).unwrap());
        // The third row failed. Both prior records must still be readable,
        // with no partial trailing packet or unpublished descriptor.
        assert!(s.copy_history(1, &[]).unwrap());
        check_pair(&mut s);
        return;
    }
    for len in [0, 31, 33] {
        assert_eq!(
            s.append_row(1, &mut vec![0; len], 60, 11, true, false, &mut meta)
                .unwrap(),
            99
        );
    }
    for len in [0, 6, 8] {
        assert_eq!(
            s.append_row(1, &mut row(0), 60, 11, true, false, &mut vec![0; len])
                .unwrap(),
            99
        );
    }
    assert!(s.publish(1, &mut []).unwrap());
    assert!(!s.create_history(0, 3601, 0, 0, 0, &mut []).unwrap());
    assert!(!s.create_history(0, 6, 2, 0, 0, &mut [0; 30]).unwrap());
    assert!(s.create_history(0, 6, 2, 0, 0, &mut image).unwrap());
    assert!(!s.create_history(0, 6, 2, 0, 0, &mut image).unwrap());
    assert_eq!(&image[..3], &[16, 6, 2]);
    assert!(!s.copy_history(0, &[1; 351]).unwrap());
    let saved = image;
    assert!(s
        .change(0, 1, 7, 210, false, &[], &mut dst, &mut image)
        .unwrap());
    assert_eq!(image[4], 7);
    assert_eq!(image[30], 210);
    assert!(s.copy_history(0, &saved).unwrap());
    assert!(s
        .change(0, 4, 0, 0, false, &[], &mut dst, &mut image)
        .unwrap());
    assert_eq!(saved, image);
    let mut longer = [123; 353];
    assert!(s
        .change(0, 4, 0, 0, false, &[], &mut dst, &mut longer)
        .unwrap());
    assert_eq!(longer, [123; 353]);

    assert_eq!(
        s.append_row(1, &mut row(0), 60, 10, true, false, &mut meta)
            .unwrap(),
        8
    );
    assert!(!s.lookup(1, 0, false).unwrap());
    assert_eq!(
        s.append_row(1, &mut row(0), 60, 11, true, false, &mut meta)
            .unwrap(),
        0
    );
    assert_eq!(&meta[..6], &[1, 1, 7, 15360, 60, 60]);
    let mut cached = meta;
    assert_eq!(
        s.append_row(1, &mut row(0), 30, 11, true, true, &mut cached)
            .unwrap(),
        14
    );
    assert_eq!(
        s.append_row(1, &mut row(0), 60, 10, true, true, &mut cached)
            .unwrap(),
        8
    );
    assert_eq!(cached, meta);
    assert_eq!(
        s.append_row(1, &mut row(2), 60, 11, true, false, &mut meta)
            .unwrap(),
        0
    );
    assert!(s.lookup(1, 0, false).unwrap());
    assert!(!s.lookup(1, 0, true).unwrap());
    assert!(s.lookup(1, 1, true).unwrap());
    assert!(!s.lookup(1, 1, false).unwrap());
    assert!(!s.lookup(1, 2, false).unwrap());
    check_pair(&mut s);
    let mut framed = row(0);
    framed[28] = 2;
    framed[25] = 3;
    assert_eq!(
        s.append_row(1, &mut framed, 60, 11, false, true, &mut cached)
            .unwrap(),
        8
    );
    check_pair(&mut s);
    assert_eq!(
        s.append_row(1, &mut framed, 60, 11, true, true, &mut cached)
            .unwrap(),
        0
    );
    assert_eq!(&framed[23..26], &[1, 0, 3]);
    let mut runs = [7; 3];
    assert!(s.frame_runs(1, &mut runs).unwrap());
    assert_eq!(runs, [0, 0, 3]);
    let mut bytes = [0xff; 576];
    assert!(s.publish(1, &mut bytes).unwrap());
    assert_eq!(&bytes[384 + 112..384 + 120], &[0, 0, 0, 0, 3, 0, 0, 0]);
}

fn check_pair(s: &mut host::Session) {
    let mut g = [0u32; 19];
    let mut tick = [77];
    for n in [18, 20] {
        assert_eq!(
            s.generation_deadline(1, &vec![0; n], &mut tick).unwrap(),
            99
        );
        assert_eq!(tick, [77]);
    }
    for n in [0, 2] {
        assert_eq!(s.generation_deadline(1, &g, &mut vec![0; n]).unwrap(), 99);
    }
    for id in [1, 2, u32::MAX] {
        g[0] = id;
        assert_eq!(s.generation_deadline(1, &g, &mut tick).unwrap(), 15);
        assert_eq!(tick, [77]);
    }
    g[0] = 0;
    for (burst, until, phase, want) in [
        (0, 0, 0, u64::MAX),
        (0, 1, 0, 76),
        (0, 1, 255, 77),
        (1, 0, 0, 65),
        (1, 1, 1, 66),
    ] {
        g[1] = burst;
        g[2] = 4;
        g[4] = phase;
        g[5] = 15;
        g[7] = until;
        assert_eq!(s.generation_deadline(1, &g, &mut tick).unwrap(), 0);
        assert_eq!(tick, [want]);
    }
    for n in [383, 385] {
        let mut wrong = vec![0xa5; n];
        assert!(!s.publish(1, &mut wrong).unwrap());
        assert_eq!(wrong, vec![0xa5; n]);
    }
    for n in [1, 3] {
        let mut wrong = vec![7; n];
        assert!(!s.frame_runs(1, &mut wrong).unwrap());
        assert_eq!(wrong, vec![7; n]);
    }
    let mut runs = [7; 2];
    assert!(s.frame_runs(1, &mut runs).unwrap());
    assert_eq!(runs, [0, 0]);
    let mut bytes = [0xa5; 384];
    assert!(s.publish(1, &mut bytes).unwrap());
    assert_eq!(&bytes[..12], &[1, 0, 0, 0, 1, 0, 0, 0, 7, 0, 0, 0]);
    assert_eq!(&bytes[112..120], &[3, 0, 0, 0, 8, 0, 0, 0]);
    assert_eq!(&bytes[132..192], &[0; 60]);
    assert_eq!(&bytes[192 + 24..192 + 28], &[1, 0, 0, 0]);
    assert_eq!(
        &bytes[192 + 112..192 + 120],
        &[255, 255, 255, 255, 1, 0, 0, 0]
    );
    assert_eq!(&bytes[192 + 132..], &[0; 60]);
}
