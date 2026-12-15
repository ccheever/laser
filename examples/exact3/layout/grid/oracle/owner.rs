use gd_native::host::Session;

fn main() {
    let mut s = Session::new(2).unwrap();
    for i in 0..64 {
        s.create(0).unwrap();
        s.create(1).unwrap();
        assert!(s.create(1).is_err());
        assert_eq!(s.split(0, b"[x] 1fr", false, 0).unwrap(), 3);
        assert_eq!(s.split(0, b"2px", false, 0).unwrap(), 0);
        let mut short = [99; 2];
        assert!(!s.read_sizes(0, &mut short).unwrap());
        assert_eq!(short, [99, 99]);
        let mut answer = [42; 2];
        assert!(!s
            .query(0, 0, &[255], b"", 0, 0, 0, false, &mut answer)
            .unwrap());
        assert_eq!(answer, [42; 2]);
        match i % 4 {
            0 => assert_eq!(s.split(1, b"[valid] x [broken", false, 0).unwrap(), 0),
            1 => assert!(!s.areas(1, b"a b a", &[5], false).unwrap()),
            2 => assert!(!s.merge(1, b"x", &[0, 1, 2, 1, 1]).unwrap()),
            _ => assert_eq!(s.split(1, &[0xff], false, 0).unwrap(), 0),
        }
        assert!(!s
            .query(1, 0, b"x", b"", 0, 0, 0, false, &mut answer)
            .unwrap());
        assert_eq!(answer, [42; 2]);
        assert_eq!(s.dimensions(1).unwrap(), 0);
        assert!(s
            .query(0, 0, b"x", b"", 0, 0, 0, false, &mut answer)
            .unwrap());
        assert_eq!(answer, [4294967297, 0]);
        assert!(s.merge(0, b"", &[7]).unwrap());
        assert!(s.merge(0, b"", &[3]).unwrap());
        let mut key = [0];
        let mut meta = [0; 4];
        assert!(s.snapshot(0, false, &mut key, &mut meta).unwrap());
        assert_eq!(key, [b'x']);
        assert_eq!(meta, [7, 1, 1, 1]);
        s.destroy(1).unwrap();
        assert!(s.dimensions(1).is_err());
        s.create(1).unwrap();
        assert_eq!(s.split(1, b"1px", false, 0).unwrap(), 3);
        s.restart();
        assert!(s.dimensions(0).is_err());
        assert!(s.dimensions(1).is_err());
    }
    println!("64");
}
