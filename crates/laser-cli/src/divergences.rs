//! Boundary to the syntax lane's versioned Rust/Laser divergence ledger.
use laser_core::Json;
use laser_core::divergence::LEDGER;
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
        None => format!("(divergence {id}: not in the ledger)"),
    }
}
