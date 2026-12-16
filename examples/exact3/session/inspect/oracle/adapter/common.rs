use inspect_k::ffi as k;

fn inspect_string(mut render: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    let mut dst = vec![0; 128];
    loop {
        let n = render(&mut dst).expect("inspection trap");
        if n == -1 {
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        assert!(n >= 0 && n as usize <= dst.len());
        dst.truncate(n as usize);
        return String::from_utf8(dst).unwrap();
    }
}
