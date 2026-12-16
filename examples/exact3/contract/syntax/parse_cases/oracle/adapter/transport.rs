
fn pair_words((first, last): (Span, Span)) -> [u32; 10] {
    let mut pair = [0; 10];
    pair[..5].copy_from_slice(&span_words(first));
    pair[5..].copy_from_slice(&span_words(last));
    pair
}

impl OccurrenceLoan {
    fn push(&mut self, pair: (Span, Span)) {
        self.0.push(pair_words(pair));
    }
}

impl blocks::CstSink {
    pub(crate) fn record(&mut self, start_raw: u32, end_raw: u32, kind: crate::cst::SyntaxKind) {
        if end_raw > start_raw {
            self.events.push(blocks::CstEvent {
                start_raw,
                end_raw,
                kind,
                seq: self.events.len().try_into().unwrap(),
            });
        }
    }
}
