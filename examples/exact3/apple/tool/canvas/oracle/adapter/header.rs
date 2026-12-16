pub(super) fn header() -> String {
    let mut dst = vec![0; 512];
    loop {
        let n = crate::ffi::at_canvas_header(&mut dst).unwrap();
        if n < 0 {
            dst.resize((-n) as usize, 0);
            continue;
        }
        dst.truncate(n as usize);
        return String::from_utf8(dst).unwrap();
    }
}
