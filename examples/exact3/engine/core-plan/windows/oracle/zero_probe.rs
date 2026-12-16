include!("abi/zero.rs");
fn main() {
    let mut session = host::Session::new(2).unwrap();
    session.create(0).unwrap();
    session.create(1).unwrap();
    let mut dst = [0u8; 8];
    assert_eq!(session.send(0, 3, 0, "π".as_bytes(), &mut dst), Ok(0));
    assert_eq!(session.send(0, 5, 0, "π".as_bytes(), &mut dst), Ok(1));
    assert_eq!(session.send(1, 5, 0, "π".as_bytes(), &mut dst), Ok(0));
    assert_eq!(session.send(0, 7, 0, &[], &mut dst), Ok(3));
    assert_eq!(&dst[..2], "π".as_bytes());
    for op in [0, 8, 2] {
        assert_eq!(session.send(0, op, 0, &[], &mut dst), Ok(0));
    }
    assert_eq!(session.send(0, 6, 0, &[], &mut dst), Ok(1));
}
