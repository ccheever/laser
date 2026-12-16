// Optional release stress check, compiled separately to bound memory.
// Reuse one loan, checking every output and advancing a u64 cursor.
#![allow(non_snake_case)]
include!(env!("AA_BINDING"));
fn main() {
    let mut block = vec![b'x'; 65537];
    let mut dst = vec![0; block.len()];
    let total = (1u64 << 32) + 9;
    let head = b"https://x/?skip=";
    let tail = b"&%72edirect_uri=com.exact.notebook:/oauth";
    let mut bounds = [0u64; 3];
    let mut state = [0u8; 38];
    let mut page = vec![0u8; block.len()+24];
    assert!(ffi::aa_url_range(head, &mut bounds).unwrap());
    let kept = ffi::aa_project(head, false, &mut state, &mut page).unwrap() as usize;
    assert_eq!(&page[..kept], b"https://x/?");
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
        assert!(ffi::aa_url_range(s, &mut bounds).unwrap());
        assert_eq!(ffi::aa_project(s, false, &mut state, &mut page[kept..]).unwrap(), 0);
        at += u64::try_from(n).unwrap();
        loans += 1;
    }
    assert_eq!(at, total);
    assert_eq!(ffi::aa_text_room(at, 3, 4).unwrap(), total + 135);
    assert_eq!(ffi::aa_namespace(b"/x", b"svc", true, false).unwrap(), 30);
    assert_eq!(ffi::aa_read(true, 0, &[0xff]).unwrap(), 28);
    assert!(ffi::aa_url_range(tail, &mut bounds).unwrap());
    let full = total + (head.len()+tail.len()) as u64;
    assert_eq!(bounds, [full,0,full]);
    let n = ffi::aa_project(tail, true, &mut state, &mut page[kept..]).unwrap() as usize;
    let mut scheme = [0; 32];
    let len = ffi::aa_sheet(b"com.exact.notebook:/oauth", &page[..kept+n], false,
        &mut [0; 128], &mut [0; 1024], &mut [0; 1024], &mut scheme).unwrap();
    assert_eq!(len, 18);
    assert_eq!(&scheme[..18], b"com.exact.notebook");
    println!("{full} URL bytes projected into {} bytes", kept+n);
    println!("{at} bytes in {loans} loans");
}
