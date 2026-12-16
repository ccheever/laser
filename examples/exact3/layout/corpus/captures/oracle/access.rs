pub fn lc_header(corpus: Corpus, set: Set, key: &str) -> String {
    header(corpus, set, key)
}
pub fn lc_generation(a: &str, b: &str) -> String {
    generation(a, b)
}
pub fn lc_drift() -> Vec<String> {
    sample_drift(
        CORPORA[0],
        Set::Development,
        &[(0, Expected::Frames(vec![None]))],
        vec![(0, vec![None])],
    )
}
