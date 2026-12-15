impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut dst = vec![0; self.message.len() + 32];
        let len = ffi::svg_display(self.line as u64, self.message.as_bytes(), &mut dst).unwrap();
        f.write_str(std::str::from_utf8(&dst[..len as usize]).unwrap())
    }
}
