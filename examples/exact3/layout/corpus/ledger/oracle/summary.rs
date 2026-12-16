#[derive(Default)]
struct Summary {
    rows: Vec<u32>,
    bytes: Vec<u8>,
}
impl Summary {
    fn push(&mut self, document: &Node, digest: &str, outcome: Option<&Outcome>) {
        let (row, keys) = crate::lc_ledger::observe(
            document,
            digest,
            outcome,
            self.bytes.len().try_into().unwrap(),
        );
        self.rows.extend(row);
        self.bytes.extend(keys);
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
