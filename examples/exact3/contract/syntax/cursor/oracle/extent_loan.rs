// The grammar lends pairs of complete spans. Keep transport bytes only.
// K selects the keys, coordinate matches, occurrence IDs and live lengths.
fn span_words(s: Span) -> [u32; 5] {
    [s.line, s.col, s.end_col, s.source_id, s.expression.map_or(0, |id| id.get())]
}

fn span_result(row: &[u32]) -> Span {
    Span {
        line: row[0], col: row[1], end_col: row[2], source_id: row[3],
        expression: std::num::NonZeroU32::new(row[4]),
    }
}

#[derive(Default)]
struct SpanLoan(Vec<u32>);

impl SpanLoan {
    fn insert(&mut self, key: Span, value: Span) {
        self.0.extend(span_words(key));
        self.0.extend(span_words(value));
    }

    fn get(&self, key: &Span) -> Option<Box<Span>> {
        let mut ids = [0];
        let count = syntax_ffi::cs_p_span_map(&self.0, &span_words(*key), &mut ids).unwrap();
        match count {
            0 => None,
            1 => Some(Box::new(span_result(&self.0[10 * ids[0] as usize + 5..]))),
            _ => unreachable!(),
        }
    }

    fn publish(self) -> std::collections::BTreeMap<Span, Span> {
        let mut ids = vec![0; self.0.len()/5];
        let count = syntax_ffi::cs_p_span_map(&self.0, &[], &mut ids).unwrap();
        ids[..2 * count as usize].chunks_exact(2).map(|row| {
            (span_result(&self.0[10 * row[0] as usize..]),
             span_result(&self.0[10 * row[1] as usize + 5..]))
        }).collect()
    }
}

#[derive(Default)]
struct ParserSpans {
    names: SpanLoan,
    sources: SpanLoan,
    extents: SpanLoan,
    other: NameSpans,
}

impl std::ops::Deref for ParserSpans {
    type Target = NameSpans;
    fn deref(&self) -> &NameSpans { &self.other }
}
impl std::ops::DerefMut for ParserSpans {
    fn deref_mut(&mut self) -> &mut NameSpans { &mut self.other }
}

impl ParserSpans {
    fn name(&self, span: Span) -> Span {
        self.names.get(&span).map_or(span, |value| *value)
    }

    fn extend(&mut self, mut other: ParserSpans) -> Result<(), u32> {
        self.other.extend(other.other)?;
        self.names.0.append(&mut other.names.0);
        self.sources.0.append(&mut other.sources.0);
        self.extents.0.append(&mut other.extents.0);
        Ok(())
    }

    fn publish(self) -> NameSpans {
        NameSpans {
            names: self.names.publish(),
            sources: self.sources.publish(),
            extents: self.extents.publish(),
            ..self.other
        }
    }
}

#[derive(Default)]
struct OccurrenceLoan(Vec<[u32; 10]>);

impl OccurrenceLoan {
    fn len(&self) -> usize { self.0.len() }

    fn close(&mut self, mark: usize, keep: bool) {
        let n = syntax_ffi::cs_p_extent_close(
            self.len().try_into().unwrap(), mark.try_into().unwrap(), keep,
        ).unwrap();
        assert_ne!(n, u32::MAX);
        self.0.truncate(n as usize);
    }

    fn publish(self) -> Vec<(Span, Span)> {
        self.0.iter().map(|row| (span_result(row), span_result(&row[5..]))).collect()
    }
}
