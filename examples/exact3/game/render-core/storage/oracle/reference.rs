#![allow(dead_code)]
mod mirror;
include!("order_cases.rs");
fn words(kind: &str, row: &[u32]) {
    println!(
        "{} {}",
        kind,
        row.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
}
include!("mirror_cases.rs");
fn main() {
    poses::harvest_pages();
    poses::harvest_runs();
    poses::harvest_endpoints();
    poses::harvest_generations();
    poses::harvest_index();
    poses::harvest_owners();
    poses::harvest_leases();
    poses::harvest_claims();
    poses::harvest_sparse();
    poses::harvest_scope();
    order::harvest();
    order::exercise();
    order::decisions();
    order::harvest_rows();
    traces();
    dirty_trace();
}
