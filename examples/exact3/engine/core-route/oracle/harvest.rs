// Import all original tests as modules. The public call sites see two
// interceptors. The engine and both interceptors link unmodified Rust.
extern crate exact_core_route as stock;
extern crate self as exact_core_route;
use exact_location::Refusal;
use exact_plan::Plan;
use std::{io::Write, sync::Mutex};
#[path = "queries.rs"]
mod queries;
#[path = "url_tables.rs"]
mod url_tables;
#[path = "urls.rs"]
mod urls;
mod wire;

static OUTPUT: Mutex<Option<(std::io::BufWriter<std::fs::File>, Vec<u32>)>> = Mutex::new(None);
fn hex(b: &[u8]) -> String {
    b.iter().map(|c| format!("{c:02x}")).collect()
}
fn save(p: &Plan, raw: &str, mode: u32, r: Result<String, Refusal>) -> Result<String, Refusal> {
    let data = wire::Wire::plan(p).unwrap().0;
    let mut guard = OUTPUT.lock().unwrap();
    let (f, last) = guard.get_or_insert_with(|| {
        (
            std::io::BufWriter::new(
                std::fs::File::create(std::env::var("ROUTE_VECTORS").unwrap()).unwrap(),
            ),
            vec![],
        )
    });
    if *last != data {
        writeln!(
            f,
            "plan {}",
            hex(&data
                .iter()
                .flat_map(|n| n.to_le_bytes())
                .collect::<Vec<_>>())
        )
        .unwrap();
        *last = data;
    }
    let (code, v, fix) = match &r {
        Ok(v) => (0, v, ""),
        Err(e) => (e.reason.clone() as u32 + 1, &e.detail, e.fix),
    };
    writeln!(
        f,
        "url {mode} {} {code} {} {}",
        hex(raw.as_bytes()),
        hex(v.as_bytes()),
        hex(fix.as_bytes())
    )
    .unwrap();
    f.flush().unwrap();
    r
}
pub fn canonical_url(p: &Plan, raw: Option<&str>) -> Result<String, Refusal> {
    save(
        p,
        raw.unwrap_or(""),
        if raw.is_none() { 2 } else { 0 },
        stock::canonical_url(p, raw),
    )
}
pub fn web_entry_url(p: &Plan, raw: &str) -> Result<String, Refusal> {
    save(p, raw, 1, stock::web_entry_url(p, raw))
}
