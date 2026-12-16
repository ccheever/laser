include!(concat!(env!("W"), "/store/store.rs"));
fn main() {
    let mut s = host::Session::new(2).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
    let mut dims = [0; 2];
    let mut checked = 0;
    for n in [0, 1, 2, 3, 32, 96, 1280, u32::MAX] {
        for p in 1..=100 {
            assert!(s.set_scale(0, 7, p).unwrap());
            let width = (u64::from(n) * u64::from(p) / 100).max(1) as u32;
            let result = s.scale_pass(0, 7, n, n, false, false, &mut dims).unwrap();
            if width == n {
                assert_eq!(result, 1);
            } else {
                assert_eq!(result, 2);
                assert_eq!(dims, [width; 2]);
            }
            assert_eq!(
                s.scale_pass(0, 7, n, n, false, false, &mut dims).unwrap(),
                0
            );
            assert_eq!(s.scale_pass(0, 7, n, n, true, true, &mut dims).unwrap(), 1);
            assert!(s.forget_scale(0, 7).unwrap());
            assert!(!s.forget_scale(0, 7).unwrap());
            checked += 1;
        }
    }
    assert_eq!(s.declare(0, 55, true, true, true, false).unwrap(), 0);
    assert_eq!(s.declare(0, 55, true, true, true, false).unwrap(), 1);
    assert_eq!(s.lookup(0, 55).unwrap(), 1);
    assert_eq!(s.lookup(0, 54).unwrap(), 0);
    assert_eq!(s.lookup(1, 55).unwrap(), 0);
    assert_eq!(s.mode(0, true).unwrap(), 5);
    assert_eq!(s.begin(0, 8, 5).unwrap(), 1);
    assert_eq!(s.begin(0, 8, 5).unwrap(), 0);
    for i in (0..64).rev() {
        assert!(s.put(0, 8, i, 0, i, true, &[0; 272]).unwrap());
    }
    assert!(s.schedule(0, 8, 64, 96, 54, false, false, true).unwrap());
    assert!(!s.schedule(0, 8, 64, 96, 54, false, false, true).unwrap());
    assert!(s.scene(0, 8, true).unwrap());
    assert!(s.schedule(0, 8, 64, 96, 54, false, false, true).unwrap());
    assert_eq!(s.view_count(0).unwrap(), 1);
    assert_eq!(s.count(0, 8).unwrap(), 64);
    assert_eq!(s.entry_at(0, 8, u32::MAX).unwrap(), 0);
    assert_eq!(s.requirements(0, 8, false).unwrap(), 7);
    assert_eq!(s.automatic(0, 8, 0).unwrap(), 0);
    assert!(s.until(0, 8, false).unwrap());
    assert!(!s.until(0, 8, true).unwrap());
    let mut p = [0u8; 272];
    let mut ids = [0; 2];
    assert!(!s.publish(0, 8, 0, &mut p[..271], &mut ids).unwrap());
    assert!(s.publish(0, 8, 63, &mut p, &mut ids).unwrap());
    assert_eq!(ids, [0, 63]);
    assert_eq!(p[264], 1);
    p[264] = 0;
    p[255] = 77;
    assert_eq!(s.change(0, 8, 63, 0, true, &mut p).unwrap(), 64);
    assert_eq!(p[264], 1);
    assert!(s.moving(0, 8).unwrap());
    assert_eq!(s.settle(0, 8, 0, &mut p, &mut ids).unwrap(), 64);
    assert_eq!((p[127], ids[0]), (77, 63));
    assert!(!s.moving(0, 8).unwrap());
    assert_eq!(s.settle(0, 8, 64, &mut p, &mut ids).unwrap(), 0);
    assert!(s.forget(0, 8).unwrap());
    assert_eq!(s.begin(0, 8, 6).unwrap(), 2);
    for i in 0..64 {
        assert!(!s.finish(0, 8).unwrap());
        assert_eq!(s.ordered(0, 8, 0).unwrap(), i + 1);
        assert_eq!(s.erase(0, 8, i as u32, 0, true).unwrap(), i + 1);
    }
    assert!(s.finish(0, 8).unwrap());
    assert_eq!(s.begin(0, 8, 5).unwrap(), 1);
    assert_eq!(s.declare(1, 55, true, true, true, false).unwrap(), 0);
    s.destroy(0).unwrap();
    assert!(s.begin(0, 8, 6).is_err());
    s.create(0).unwrap();
    assert_eq!(s.declare(0, 55, true, true, true, false).unwrap(), 0);
    println!("{checked}");
}
