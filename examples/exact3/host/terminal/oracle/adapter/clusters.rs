pub(crate) trait TerminalClusters {
    fn term_indices(&self, paragraph: bool) -> impl Iterator<Item = (usize, &str)>;
    fn term_clusters(&self) -> impl Iterator<Item = &str> {
        self.term_indices(false).map(|(_, s)| s)
    }
}
impl TerminalClusters for str {
    fn term_indices(&self, paragraph: bool) -> impl Iterator<Item = (usize, &str)> {
        let mut ends = vec![0; self.len()];
        let n = crate::k::term_measure_boundaries(self.as_bytes(), paragraph, &mut ends).unwrap();
        assert!(n as usize <= ends.len());
        let mut at = 0;
        ends.into_iter().take(n as usize).map(move |end| {
            let start = at;
            at = end as usize;
            (start, &self[start..at])
        })
    }
}
