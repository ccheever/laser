// Replay through the same growth and return path as the build copy.
#[path = "abi/symbols.rs"]
mod cli_k;
mod pack;
use pack::Pack;
type Writer = fn(&[u8], &mut [u8]) -> Result<i64, cli_k::LaserError>;
include!("probe.rs");

fn loan(data: &[u8]) -> Pack {
    let mut p = Pack::default();
    p.rows.extend_from_slice(data);
    p
}

fn main() {
    let cases: Vec<(String, Vec<u8>, String)> =
        serde_json::from_slice(&std::fs::read("cases.json").unwrap()).unwrap();
    let mut total = 0;
    for (name, writer) in writers() {
        let mut tested = false;
        for (key, data, answer) in &cases {
            if key != name {
                continue;
            }
            let result = project(loan(data), writer);
            assert_eq!(result, *answer, "{name}");
            tested = true;
            total += 1;
        }
        assert!(tested);
    }
    assert_eq!(total, cases.len());
    println!("{total}");
}
