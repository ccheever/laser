use crate::wire::*;
use crate::*;
use std::io::Write;
thread_local! {
    static SEEN: std::cell::RefCell<std::collections::BTreeSet<Vec<u32>>> = Default::default();
}
pub fn save(s: &[u32]) {
    if !SEEN.with(|set| set.borrow_mut().insert(s.to_vec())) {
        return;
    }
    let Ok(path) = std::env::var("LA_INPUT") else {
        return;
    };
    let text = s.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
    let line = format!("{}\t{text}\n", std::thread::current().name().unwrap_or("?"));
    std::fs::OpenOptions::new()
        .append(true)
        .open(path)
        .unwrap()
        .write_all(line.as_bytes())
        .unwrap();
}
pub fn style(op: u32, b: &BoxStyle, extra: &[u32]) {
    save(&styled(op, b, extra)[..14 + extra.len()]);
}
