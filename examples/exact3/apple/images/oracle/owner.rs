include!(env!("AIM_STORE"));
fn main() {
    let mut s = host::Session::new(2).unwrap();
    assert!(s.pending(0).is_err());
    s.create(0).unwrap();
    assert_eq!(s.pending(0), Ok(0));
    assert_eq!(s.index(0, 0), Ok(u32::MAX));
    assert_eq!(s.pop(0), Ok(u32::MAX));
    for i in 0..8 {
        assert_eq!(s.append(0), Ok(i));
    }
    for i in 0..4 {
        assert_eq!(s.pop(0), Ok(i));
    }
    for i in [0, 1, 2, 3, 8, 9] {
        assert_eq!(s.append(0), Ok(i));
    }
    assert_eq!(s.pending(0), Ok(10));
    for (i, id) in [4, 5, 6, 7, 0, 1, 2, 3, 8, 9].into_iter().enumerate() {
        assert_eq!(s.index(0, i as u32), Ok(id));
    }
    for id in [4, 5, 6, 7, 0, 1, 2, 3, 8, 9] {
        assert_eq!(s.pop(0), Ok(id));
    }
    for id in [10, 0, 3, 7, u32::MAX] {
        assert_eq!(s.has(0, id), Ok(false));
        assert_eq!(s.put(0, id, u64::from(id) + 1, false), Ok(true));
        assert_eq!(s.has(0, id), Ok(true));
        assert_eq!(s.get(0, id), Ok(u64::from(id) + 1));
    }
    for id in [3, u32::MAX, 0, 10, 7] {
        assert_eq!(s.put(0, id, 0, true), Ok(true));
        assert_eq!(s.has(0, id), Ok(false));
        assert_eq!(s.get(0, id), Ok(0));
    }
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.pending(0), Ok(0));
    assert_eq!(s.append(0), Ok(0));
    println!("owner checks passed");
}
