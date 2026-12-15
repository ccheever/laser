impl Refusal {
    pub fn code(&self) -> &'static str {
        static CODES: [std::sync::OnceLock<String>; 8] = [const { std::sync::OnceLock::new() }; 8];
        let mut buf = [0; 16];
        let n = st_k::st_refusal(self.why as u32, true, &[], &[], &mut buf).unwrap();
        CODES[self.why as usize]
            .get_or_init(|| String::from_utf8(buf[..usize::try_from(n).unwrap()].to_vec()).unwrap())
    }
}
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let records = self
            .refusals
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        let mut buf = vec![0; self.path.len() + records.len() + 128];
        let n = st_k::st_refusal(
            self.why as u32,
            false,
            self.path.as_bytes(),
            records.as_bytes(),
            &mut buf,
        )
        .unwrap();
        f.write_str(std::str::from_utf8(&buf[..usize::try_from(n).unwrap()]).unwrap())
    }
}
