// Optional release stress check, compiled separately to bound memory.
// Reuse one loan, checking every output and advancing a u64 cursor.
#![allow(non_snake_case)]
include!(env!("AA_BINDING"));
fn main() {
    let mut block = vec![b'x'; 65537];
    let mut dst = vec![0; block.len()];
    let total = (1u64 << 32) + 9;
    let mut at = 0u64;
    let mut loans = 0u64;
    while at < total {
        let remain = total - at;
        let count = usize::try_from(remain.min(65537)).unwrap();
        block[0] = if at == 0 { b'x' } else { b'.' };
        let last = remain <= 65537;
        let n = usize::try_from(ffi::aa_window(&block[..count], last).unwrap()).unwrap();
        assert_eq!(n, if last { count } else { count - 1 });
        let s = &block[..n];
        assert!(std::str::from_utf8(s).is_ok());
        assert_eq!(ffi::aa_read(true, 0, s).unwrap(), 20);
        assert_eq!(ffi::aa_namespace(s, b"svc", true, at == 0).unwrap(), 20);
        assert_eq!(ffi::aa_answer(0, s, &mut dst[..n]).unwrap(), i64::try_from(n).unwrap());
        assert_eq!(&dst[..n], s);
        at += u64::try_from(n).unwrap();
        loans += 1;
    }
    assert_eq!(at, total);
    assert_eq!(ffi::aa_text_room(at, 3, 4).unwrap(), total + 135);
    assert_eq!(ffi::aa_namespace(b"/x", b"svc", true, false).unwrap(), 30);
    assert_eq!(ffi::aa_read(true, 0, &[0xff]).unwrap(), 28);
    println!("{at} bytes in {loans} loans");
}
