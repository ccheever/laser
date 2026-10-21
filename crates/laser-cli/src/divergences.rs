//! Boundary to the syntax lane's versioned Rust/Laser divergence ledger.
use laser_core::Json;
pub(crate) struct Divergence {
    pub id: &'static str,
    pub rust: &'static str,
    pub laser: &'static str,
    pub reason: &'static str,
}
// LANE-STUB: use laser_core::divergence::LEDGER once the core API is available.
const LEDGER: &[Divergence] = &[];
pub(crate) fn items() -> Vec<Json> {
    LEDGER
        .iter()
        .map(|d| {
            let mut item = Json::object();
            item.set("id", d.id);
            item.set("rust", d.rust);
            item.set("laser", d.laser);
            item.set("reason", d.reason);
            item
        })
        .collect()
}
pub(crate) fn human(id: &str) -> String {
    match LEDGER.iter().find(|d| d.id == id) {
        Some(d) => format!("(divergence {id}: {})", d.laser),
        None => format!("(divergence {id}: Laser form unavailable; ledger not installed)"),
    }
}
