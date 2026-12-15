fn refusal(family: u8, code: i32, kind: u8, name: &str) -> String {
    let mut bytes = vec![0; name.len() + 128];
    let n = k::web_design_error(family, code, kind, name.as_bytes(), &mut bytes).unwrap();
    bytes.truncate(usize::try_from(n).unwrap());
    String::from_utf8(bytes).unwrap()
}
fn message(status: i64, kind: u8, name: &str) -> String {
    refusal(1, i32::try_from(status).unwrap(), kind, name)
}
fn design_refused(code: i32, name: &str) -> String {
    refusal(0, code, 0, name)
}
