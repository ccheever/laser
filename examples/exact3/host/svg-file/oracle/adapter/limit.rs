impl fmt::Display for Limit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut dst = [0; 96];
        let n = ffi::svg_message(*self as u32 + 2, 0, b"", b"", b"", &mut dst).unwrap();
        f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())
    }
}
