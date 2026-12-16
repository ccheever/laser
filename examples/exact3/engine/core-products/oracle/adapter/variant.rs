include!(env!("BINDINGS"));

pub fn variant(s: &str, f: &str, r: &str) -> String {
    let mut dst = vec![0; s.len()];
    loop {
        let n = ffi::cp_variant(s.as_bytes(), f.as_bytes(), r.as_bytes(), &mut dst).unwrap();
        assert!(n <= u32::MAX as u64);
        if n <= dst.len() as u64 {
            dst.truncate(n as usize);
            return String::from_utf8(dst).unwrap();
        }
        dst.resize(n as usize, 0);
    }
}
