// Appended to spans.rs in the scratch copy: once to the stock file and
// once to the adapter, so both answer the same assertions.
#[cfg(test)]
mod walk_audit {
    use crate::ast::ExpressionRanges;
    use crate::{Span, VisitSpans};

    // ExpressionRanges is pub(crate): only code inside the crate can call
    // its VisitSpans directly. The visitor moves every source ID by ten.
    #[test]
    fn expression_ranges_visit_directly() {
        let mut r = ExpressionRanges::default();
        r.0.insert(5, vec![(Span::at(1, 1, 2, 5), Span::at(1, 3, 4, 5))]);
        r.0.insert(6, vec![]);
        let mut seen = vec![];
        r.visit_spans(&mut |s| {
            seen.push((s.line, s.col, s.end_col, s.source_id));
            s.source_id += 10;
        });
        seen.sort();
        assert_eq!(seen, vec![(1, 1, 1, 6), (1, 1, 2, 5), (1, 3, 4, 5)]);
        let mut keys: Vec<u32> = r.0.keys().copied().collect();
        keys.sort();
        assert_eq!(keys, vec![15, 16]);
        assert_eq!(r.0[&15], vec![(Span::at(1, 1, 2, 15), Span::at(1, 3, 4, 15))]);
        assert!(r.0[&16].is_empty());
    }

    // The empty entry reserves its ID through the synthetic span alone.
    #[test]
    fn expression_ranges_empty_source_moves() {
        let mut r = ExpressionRanges::default();
        r.0.insert(9, vec![]);
        r.visit_spans(&mut |s| s.source_id = 2);
        assert_eq!(r.0.keys().copied().collect::<Vec<_>>(), vec![2]);
    }
}
