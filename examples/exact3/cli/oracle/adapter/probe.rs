// Run the real adapter and a copy with every entry returning immediately.
// Test each entry independently, including calls the CLI may never issue.
use exact_cli::{help, reference, spec, table};
mod bridge;
mod generated;
mod skipped;

fn main() {
    let ops = table::OPERATIONS;
    let normal = [
        bridge::word(1, 2) == spec::SideEffect::Spawns.word(),
        ops.iter().all(|op| bridge::usage(op) == op.usage()),
        ops.iter().all(|op| bridge::writes(op) == op.writes()),
        ops.iter().all(|op| bridge::verb(op) == help::verb(op)),
        bridge::top() == help::top(),
        bridge::parser_refusals() == help::parser_refusals(),
        bridge::total_bytes() == help::total_bytes(),
        bridge::page() == reference::page(),
    ];
    let bypass = [
        skipped::word(1, 2) == spec::SideEffect::Spawns.word(),
        ops.iter().all(|op| skipped::usage(op) == op.usage()),
        ops.iter().all(|op| skipped::writes(op) == op.writes()),
        ops.iter().all(|op| skipped::verb(op) == help::verb(op)),
        skipped::top() == help::top(),
        skipped::parser_refusals() == help::parser_refusals(),
        skipped::total_bytes() == help::total_bytes(),
        skipped::page() == reference::page(),
    ];
    assert!(normal.iter().all(|matched| *matched), "{normal:?}");
    assert!(bypass.iter().all(|matched| !matched), "{bypass:?}");
    generated::exercise();
    println!("{}", normal.len());
}
