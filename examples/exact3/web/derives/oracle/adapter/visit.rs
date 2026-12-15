fn autofill(value: &str, sensitive: bool) -> bool {
    crate::derives_k::web_derives_field(value.as_bytes(), 1, sensitive as u8).unwrap() == 1
}
fn password(value: &str) -> bool {
    crate::derives_k::web_derives_field(value.as_bytes(), 0, 0).unwrap() == 1
}
