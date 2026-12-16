pub fn fetch_link(empty: bool, failures: bool, pages: bool, ids: &[u32]) -> String {
    let mut order = vec![0; ids.len()];
    let mut dst = vec![0; 256];
    loop {
        match crate::bridge::ffi::cl_fetch_link(empty, failures, pages, ids, &mut order, &mut dst)
            .unwrap()
        {
            u32::MAX => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
            0xfffffffe => panic!("bad order loan"),
            n => {
                dst.truncate(n as usize);
                return String::from_utf8(dst).unwrap();
            }
        }
    }
}
