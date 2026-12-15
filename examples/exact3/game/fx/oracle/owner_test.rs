include!("store/store.rs");
fn main() {
    let mut s = host::Session::new(2).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
    let mut image = [0; 352];
    let mut dst = [0; 18];
    let mut meta = [0; 7];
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
                s.append_row(1, &row(k), 60, 11, true, &mut meta).unwrap(),
                0
            );
        }
        assert_eq!(
            s.append_row(1, &row(0), 60, 11, true, &mut meta).unwrap(),
            99
        );
        assert!(s.lookup(1, 0, false).unwrap());
        assert!(s.lookup(1, 1, true).unwrap());
        assert!(!s.lookup(1, 2, false).unwrap());
        assert!(s.copy_history(1, &[0; 78]).unwrap());
        return;
    }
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
        s.append_row(1, &row(0), 60, 10, true, &mut meta).unwrap(),
        8
    );
    assert!(!s.lookup(1, 0, false).unwrap());
    assert_eq!(
        s.append_row(1, &row(0), 60, 11, true, &mut meta).unwrap(),
        0
    );
    assert_eq!(&meta[..6], &[1, 1, 7, 15360, 60, 60]);
    assert_eq!(
        s.append_row(1, &row(2), 60, 11, true, &mut meta).unwrap(),
        0
    );
    assert!(s.lookup(1, 0, false).unwrap());
    assert!(!s.lookup(1, 0, true).unwrap());
    assert!(s.lookup(1, 1, true).unwrap());
    assert!(!s.lookup(1, 1, false).unwrap());
    assert!(!s.lookup(1, 2, false).unwrap());
}
