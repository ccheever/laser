mod generated {
    include!(env!("BINDINGS"));
}
pub use generated::ffi::*;

pub fn flags(values: &[bool]) -> u32 {
    values
        .iter()
        .enumerate()
        .fold(0, |mask, (i, &b)| mask | ((b as u32) << i))
}
pub fn observed(name: &str) {
    use std::io::Write;
    if let Ok(path) = std::env::var("WINDOWS_TRACE") {
        let mut fp = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        let line = format!(
            "{}\t{}\n",
            std::thread::current().name().unwrap_or("-"),
            name
        );
        fp.write_all(line.as_bytes()).unwrap();
    }
}
pub fn bytes(name: &str, mut call: impl FnMut(&mut [u8]) -> i64) -> String {
    let mut draft = vec![0; 256];
    loop {
        let size = call(&mut draft);
        if size == -1 {
            let next = draft.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(next > draft.len(), "K output exceeds a slice");
            draft.resize(next, 0);
            continue;
        }
        draft.truncate(size.try_into().unwrap());
        observed(name);
        return String::from_utf8(draft).unwrap();
    }
}
