impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let d = &self.fault;
        let nearest = d.nearest.as_deref().unwrap_or("");
        let mut buf = vec![
            0;
            self.file.len()
                + d.id.len()
                + d.message.len()
                + d.at.len()
                + d.expected.len()
                + nearest.len()
                + d.fix.len()
                + 128
        ];
        let n = st_k::st_diagnostic(
            self.file.as_bytes(),
            d.id.as_bytes(),
            d.message.as_bytes(),
            d.at.as_bytes(),
            d.expected.as_bytes(),
            nearest.as_bytes(),
            d.fix.as_bytes(),
            self.pos.line,
            self.pos.col,
            d.nearest.is_some(),
            &mut buf,
        )
        .unwrap();
        f.write_str(std::str::from_utf8(&buf[..usize::try_from(n).unwrap()]).unwrap())
    }
}
