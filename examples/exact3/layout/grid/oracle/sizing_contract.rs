include!("sizing.rs");

fn main() {
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let track = [0, 7, 0, 0, 0, 7, 0, 0, 7, 1, 7, 0, 0, 0];
    let mut result = [u64::MAX; 2];
    assert!(!s.area(0, 0, 1, &mut result).unwrap());
    assert!(!s.append(0, &track[..13]).unwrap());
    assert!(s.append(0, &track).unwrap());
    assert_eq!(s.finish(0, 0, false, 0, 0, 100, 0).unwrap(), 7);
    assert!(!s.area(0, 0, 1, &mut result[..1]).unwrap());
    assert!(!s.area(0, 1, 1, &mut result).unwrap());
    assert!(!s.area(0, 0, 2, &mut result).unwrap());
    assert_eq!(result, [u64::MAX; 2]);
    assert!(s.area(0, 0, 1, &mut result).unwrap());
    assert_eq!(result, [0, 7]);
    s.destroy(0).unwrap();
    assert!(s.area(0, 0, 1, &mut result).is_err());
}
