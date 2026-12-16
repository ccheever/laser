#[path = "mod.rs"]
mod adapter;

fn observed(writer: &'static str) {
    use std::io::Write;
    thread_local! {
        static SEEN: std::cell::RefCell<std::collections::HashSet<&'static str>> = Default::default();
    }
    if SEEN.with(|set| set.borrow_mut().insert(writer)) {
        let mut log = std::fs::OpenOptions::new()
            .append(true)
            .open(env!("PROJECTION_TRACE"))
            .unwrap();
        let row = format!(
            "{}\t{}\n",
            std::thread::current().name().unwrap_or("-"),
            writer
        );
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

pub fn painted(
    sites: &[u32],
    steps: &[u64],
    nodes: &[u32],
    regions: &[u32],
    arms: &[u32],
    bindings: &[u32],
    handlers: &[u32],
    actions: &[u32],
    data: &[u8],
    derives: &[u64],
    args: &[u64],
    slots: &[u64],
    pages: &[u64],
    resources: &[u32],
) -> Result<Vec<u32>, i64> {
    let rows = adapter::painted(
        sites, steps, nodes, regions, arms, bindings, handlers, actions, data, derives, args,
        slots, pages, resources,
    )?;
    observed("painted");
    Ok(rows)
}
