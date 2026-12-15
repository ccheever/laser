use crate::Ty;
pub(crate) use algebra_ffi::ffi as k;
type Query = fn(&[u32], &[u8], &[u8], &[u8], &[u8], &mut [u8]) -> Result<u64, k::LaserError>;
pub(crate) fn ask(f: Query, p: &[u32], a: &str, b: &str, c: &str, d: &str) -> (u32, String) {
    let mut dst = vec![0; 256];
    loop {
        let word = f(
            p,
            a.as_bytes(),
            b.as_bytes(),
            c.as_bytes(),
            d.as_bytes(),
            &mut dst,
        )
        .unwrap();
        if word == u64::MAX {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        dst.truncate(word as u32 as usize);
        return ((word >> 32) as u32, String::from_utf8(dst).unwrap());
    }
}
pub(crate) fn tag(t: &Ty) -> u32 {
    match t {
        Ty::Enum(_) => 0,
        Ty::Id(..) => 1,
        Ty::TaggedEnum(_) => 2,
        Ty::Number => 3,
        Ty::String => 4,
        Ty::Bool => 5,
        Ty::Unit => 6,
        Ty::Option(_) => 7,
        Ty::List(_) => 8,
        Ty::BoundedList(..) => 9,
        Ty::Record(_) => 10,
        Ty::Action(_) => 11,
        Ty::Unknown => 12,
    }
}
