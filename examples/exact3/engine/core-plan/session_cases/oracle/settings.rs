// Use the lead's projection of the original store fixture and keep its assertions.
use exact_core::layout_seam::Constraints;
use exact_core_plan::{Admitted, RootSettings, StyleColumn};
use exact_plan::{ActionsId, Plan, SlotsId, Value};

fn words(values: &[u64]) -> String {
    if values.is_empty() {
        return "-".to_owned();
    }
    values.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
}

fn record(trace: &str, op: u32, key: &str, rows: &[u64], input: &[u64], status: u32, result: &[u64]) {
    assert!(key.is_empty());
    println!("{trace}\t{op}\t\t{}\t{}\t{status}\t{}", words(rows), words(input), words(result));
}

include!("setting_test.rs");

fn main() {
    run();
}
