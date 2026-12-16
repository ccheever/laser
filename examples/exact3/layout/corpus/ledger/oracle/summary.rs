#[derive(Default)]
struct Summary {
    rows: Vec<u32>,
    bytes: Vec<u8>,
}
impl Summary {
    fn push(&mut self, document: &Node, digest: &str, outcome: Option<&Outcome>) {
        let (tag, row, reason) = outcome
            .map(crate::lc_ledger::details)
            .unwrap_or((5, [0; 8], ""));
        let bits = crate::lc_ledger::bits(document);
        self.rows.extend([tag, row[5] as u32, bits]);
        for s in [
            digest,
            &shape(document, true),
            &shape(document, false),
            reason,
        ] {
            self.rows.push(self.bytes.len().try_into().unwrap());
            self.bytes.extend_from_slice(s.as_bytes());
        }
        self.rows.push(self.bytes.len().try_into().unwrap());
    }
    fn output(&self, corpus: Corpus, set: Set, admission: bool) -> String {
        let id = CORPORA.iter().position(|&c| c == corpus).unwrap();
        let mut slots = vec![0; self.rows.len() / 2];
        crate::lc_ledger::text(4096, |dst| {
            crate::lc::lc_ledger_summary(
                id as u32,
                set as u32,
                &self.rows,
                &self.bytes,
                admission,
                &mut slots,
                dst,
            )
            .unwrap()
        })
    }
    fn render(&self, corpus: Corpus, set: Set) -> String {
        self.output(corpus, set, false)
    }
    fn assert_admission(&self, corpus: Corpus, set: Set) -> Result<(), String> {
        let error = self.output(corpus, set, true);
        if error.is_empty() { Ok(()) } else { Err(error) }
    }
}
const RECOVERABLE: usize = 5;
