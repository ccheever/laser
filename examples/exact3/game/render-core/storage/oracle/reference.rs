#![allow(dead_code)]
mod mirror;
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
    traces();
    dirty_trace();
}
