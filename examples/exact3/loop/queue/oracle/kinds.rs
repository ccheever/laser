use exact_loop::queue::QueueVerdict;
include!("reference.inc");

fn kind(s: &str) -> u32 {
    let names = ["check-failed", "interrupted", "merge-conflict", "message", "ownership", "table-schema"];
    refusal_kind(s).map_or(0, |k| 1 << names.iter().position(|x| *x == k).unwrap())
}

include!("unions.inc");
fn main() {
    if std::env::args().nth(1).as_deref()==Some("union") {return unions();}
    assert!(!QueueVerdict::default().passed);
    let mut samples = std::collections::BTreeSet::new();
    for path in std::env::args().skip(1) {
        let text = std::fs::read_to_string(path).unwrap();
        for token in text.split('"').skip(1).step_by(2) {
            if token.len() < 150 && refusal_kind(token).is_some() {
                samples.insert(token.to_string());
            }
        }
    }
    for name in ["check-failed","interrupted","merge-conflict","message","ownership","table-schema","unknown"] {
        for end in ["", ":", ": ", ":\0x", "x:", " :"] {
            samples.insert(format!("{name}{end}"));
        }
    }
    samples.insert(String::new());
    for s in samples {
        println!("{}", serde_json::to_string(&(&s,kind(&s))).unwrap());
    }
}
