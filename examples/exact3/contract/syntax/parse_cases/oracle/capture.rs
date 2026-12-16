// Only linked in the scratch recorder. The reference executable reads this
// stream and calls an untouched contract_syntax rlib for every answer.
fn cases_capture(op: u32, src: &str, origin: Span) {
    use std::io::Write;
    use std::sync::{Mutex, OnceLock};
    static FILE: OnceLock<Mutex<std::fs::File>> = OnceLock::new();
    let mut dst = FILE.get_or_init(|| {
        let path = std::env::var_os("CS_CASES").unwrap();
        Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap())
    }).lock().unwrap();
    let thread = std::thread::current();
    let name = thread.name().unwrap_or("-");
    let mut data = Vec::with_capacity(24 + name.len() + src.len());
    for n in [op, name.len().try_into().unwrap(), src.len().try_into().unwrap(),
              origin.line, origin.col, origin.source_id] {
        data.extend(n.to_le_bytes());
    }
    data.extend(name.as_bytes());
    data.extend(src.as_bytes());
    dst.write_all(&data).unwrap();
}
