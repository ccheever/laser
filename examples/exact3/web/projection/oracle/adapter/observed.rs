#[path = "mod.rs"]
mod adapter;

fn observed(writer: &'static str) {
    use std::io::Write;
    thread_local! {
        static SEEN: std::cell::RefCell<std::collections::HashSet<&'static str>> = Default::default();
    }
    if SEEN.with(|set| set.borrow_mut().insert(writer)) {
        let mut log = std::fs::OpenOptions::new().append(true).open(env!("PROJECTION_TRACE")).unwrap();
        let row = format!("{}\t{}\n", std::thread::current().name().unwrap_or("-"), writer);
        log.write_all(row.as_bytes()).unwrap();
    }
}

pub fn escape(text: &str) -> String {
    let result = adapter::escape(text);
    observed("escape");
    result
}

pub fn record_region_link(links: &mut Vec<String>, href: &str) {
    adapter::record_region_link(links, href);
    observed("record_region_link");
}
