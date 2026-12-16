extern crate alloc;
include!("stock_rows.rs");

#[derive(Clone, Copy, Debug, PartialEq)]
struct Byte(u8);

impl rows::Row for Byte {
    const WIDTH: usize = 1;
    fn read(bytes: &[u8]) -> Self {
        Byte(bytes[0])
    }
}

#[test]
fn take_and_swap() {
    let mut a = Rows::<Byte>::lent(b"AB");
    let lent = a.clone();
    assert_eq!(a.to_mut().len(), 2);
    let mut copy = a.clone();
    a.to_mut()[0] = Byte(b'Z');
    std::mem::swap(a.to_mut(), copy.to_mut());
    let taken = std::mem::take(a.to_mut());
    assert!(a.is_empty() && !a.is_lent());
    a.to_mut().push(Byte(b'Q'));
    assert_eq!(taken, [Byte(b'A'), Byte(b'B')]);
    assert_eq!(copy.iter().collect::<Vec<_>>(), [Byte(b'Z'), Byte(b'B')]);
    assert_eq!(a.get(0), Some(Byte(b'Q')));
    assert!(lent.is_lent() && lent.iter().eq(taken));
}
