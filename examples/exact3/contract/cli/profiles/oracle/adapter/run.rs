pub fn loan(mut op: impl FnMut(&mut [u8]) -> i64) -> Vec<u8> {
    let mut dst = vec![0; 256];
    loop {
        let n = op(&mut dst);
        if n == -1 {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        assert!(n >= 0 && n as usize <= dst.len());
        dst.truncate(n as usize);
        return dst;
    }
}
pub fn word(data: &[u8]) -> usize {
    u32::from_le_bytes(data[..4].try_into().unwrap()) as usize
}
impl View {
    pub fn run(
        &self,
        pass: &'static str,
        op: impl FnMut(&mut [u8]) -> i64,
    ) -> Result<(), Vec<CompileError>> {
        let data = loan(op);
        let mut errors = vec![];
        let mut p = 0;
        while p < data.len() {
            let end = word(&data[p..]);
            let span = self.spans[word(&data[p + 4..])];
            let text = std::str::from_utf8(&data[p + 8..end]).unwrap();
            let (id, msg) = text.split_once('\0').unwrap();
            let pass = match cli_k::cli_watch_origin(&self.data, id.as_bytes()).unwrap() {
                0 | 3 => pass,
                1 => "lower",
                2 => "snapshot",
                _ => unreachable!(),
            };
            errors.push(CompileError {
                pass,
                id: id.into(),
                message: msg.into(),
                span,
                file: None,
                related: Box::new([]),
            });
            p = end;
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}
fn plain_index(name: &str) -> usize {
    cli_k::cli_watch_plain(name.as_bytes()).unwrap() as usize
}
