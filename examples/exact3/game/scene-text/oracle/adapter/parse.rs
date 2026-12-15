pub(crate) fn is_ident(text: &str) -> bool {
    st_k::st_is_ident(text.as_bytes()).unwrap()
}

pub(crate) fn is_key(text: &str, seeds: Seeds) -> bool {
    st_k::st_is_key(text.as_bytes(), seeds.has(Seed::SegmentsUnbounded)).unwrap()
}

pub(crate) fn key_fix() -> String {
    let mut bytes = [0; 128];
    let n = st_k::st_key_fix(&mut bytes).unwrap();
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}
