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
    let selected = std::env::args().nth(1);
    let fault = std::env::args().nth(2);
    for (name, writer) in writers() {
        let mut tested = false;
        for (key, data, answer) in &cases {
            if key != name {
                continue;
            }
            let result = project(loan(data), writer);
            assert_eq!(result, *answer, "{name}");
            if !tested {
                // Substitute a different real K response at the projection
                // boundary. A path returning the saved oracle answer must fail.
                let (_, other, expected) = cases
                    .iter()
                    .find(|(k, _, s)| k == name && s != answer)
                    .unwrap();
                let mode = if selected.as_deref() == Some(name) {
                    fault.as_deref()
                } else {
                    None
                };
                let observed = match mode {
                    Some("skip") => answer.clone(),
                    Some("replace") => {
                        let _ = project(loan(other), writer);
                        answer.clone()
                    }
                    _ => project(loan(other), writer),
                };
                if observed != *expected {
                    eprintln!("response bypass: {name}");
                    std::process::exit(41);
                }
                tested = true;
            }
            total += 1;
        }
        assert!(tested);
    }
    assert_eq!(total, cases.len());
    println!("{total}");
}
