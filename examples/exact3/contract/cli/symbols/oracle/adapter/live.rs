fn project(p: Pack, writer: fn(&[u8], &mut [u8]) -> Result<i64, cli_k::LaserError>) -> String {
    let data = p.finish();
    let mut dst = vec![0; data.len().max(64)];
    loop {
        match writer(&data, &mut dst).unwrap() {
            -1 => {
                let next = dst.len().saturating_mul(2).min(u32::MAX as usize);
                assert!(next > dst.len(), "symbol projection exceeds one loan");
                dst.resize(next, 0);
            }
            n => {
                dst.truncate(usize::try_from(n).unwrap());
                return String::from_utf8(dst).unwrap();
            }
        }
    }
}

impl Graph {
    fn json(&self, sources: &Sources, name: Option<&str>, errors: &[CompileError]) -> String {
        let el = self.element_packet(sources).finish();
        let packet = self.packet(sources, name, errors, &el);
        if self.editor {
            project(packet, cli_k::cli_editor_symbols_json)
        } else {
            project(packet, cli_k::cli_symbols_json)
        }
    }
}
