pub(crate) fn is_ident(text: &str) -> bool {
    st_k::st_is_ident(text.as_bytes()).unwrap()
}

pub(crate) fn is_key(text: &str, seeds: Seeds) -> bool {
    st_k::st_is_key(text.as_bytes(),seeds.has(Seed::SegmentsUnbounded)).unwrap()
}
