// Input observer in a scratch copy only. The stock oracle computes the answers.
fn fh_note(kind: &str, words: &[u64]) {
    use std::io::Write;
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var_os("FH_TRACE").unwrap())
        .unwrap();
    let mut line = format!("{} {kind}", std::thread::current().name().unwrap());
    for word in words {
        line.push_str(&format!(" {word}"));
    }
    writeln!(log, "{line}").unwrap();
}

impl Service {
    fn fh_note(&self, op: u64, r: Option<&Request>, flag: bool, charge: [u64; 6]) {
        let extent = self.extent.get();
        let mut input = vec![
            self.owed,
            self.fraction,
            self.rewrite_priced as u64,
            self.jumped.get() as u64,
            self.need[0] as u64,
            self.need[1] as u64,
            extent[0].unwrap_or(0),
            extent[1].unwrap_or(0),
            self.space as u64,
            self.waits.get() as u64,
            self.held.get() as u64,
            self.seed as u64,
            op,
            r.map_or(0, |r| r.bytes),
            r.map_or(0, |r| r.entries),
            flag as u64,
        ];
        input.extend(charge);
        fh_note("service", &input);
    }
}
