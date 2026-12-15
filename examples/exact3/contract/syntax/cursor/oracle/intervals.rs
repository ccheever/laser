pub(crate) struct CstSink {
    /// Completed intervals in emission order.
    pub(crate) events: Vec<CstEvent>,
    raw_ids: Vec<u32>,
}

impl CstSink {
    pub(super) fn with_tokens(tokens: &[Token]) -> Self {
        Self {
            events: Vec::new(),
            raw_ids: tokens.iter().map(|t| t.raw_idx.unwrap_or(u32::MAX)).collect(),
        }
    }
}

impl Parser<'_> {
    /// K finds the next non-synthetic token in a file's raw index loan.
    pub(crate) fn mark(&self) -> Option<CstMark> {
        let sink = self.cst.as_ref()?;
        let mark = syntax_ffi::cs_p_interval_mark(&sink.raw_ids, self.pos.try_into().unwrap()).unwrap();
        (mark != u32::MAX).then_some(CstMark(mark))
    }

    /// Convert a completed interval, if any, to the grammar's event type.
    pub(crate) fn finish(&mut self, mark: Option<CstMark>, kind: SyntaxKind) {
        let Some(sink) = self.cst.as_mut() else { return };
        let mut row = [0; 4];
        let r = syntax_ffi::cs_p_interval_end(
            &sink.raw_ids,
            self.pos.try_into().unwrap(),
            mark.map_or(u32::MAX, |m| m.0),
            kind as u32,
            sink.events.len() as u32,
            &mut row,
        ).unwrap();
        assert_eq!(r.status, 0);
        if r.value == 1 {
            sink.events.push(CstEvent {
                start_raw: row[0],
                end_raw: row[1],
                kind: crate::cst_build::kind(row[2]),
                seq: row[3],
            });
        }
    }
