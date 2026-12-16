use std::io::Write;
pub fn check_forbidden_globals(source: &str) -> Result<(), exact_js_api::RuntimeFault> {
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("inputs")
        .unwrap();
    f.write_all(&(source.len() as u32).to_le_bytes()).unwrap();
    f.write_all(source.as_bytes()).unwrap();
    original::check_forbidden_globals(source)
}
