use contract_syntax::{parse, File};
use contract_types::Shapes;
use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");
include!(env!("CT_SHADOWS"));
#[path = "adapter/shadows.rs"]
mod adapted;
macro_rules! batch {
    ($lib:ident,$file:expr) => {{
        let mut s = Shapes::default();
        $lib::declare($file, &mut s);
        let values = [
            ("sum", None),
            ("sum#1", None),
            ("sortBy", Some("App")),
            ("sortBy", Some("Child")),
            ("sortBy#1", Some("Child")),
            ("sortBy", Some("Other")),
            ("at#1", Some("App")),
            ("notStandard", Some("App")),
        ]
        .map(|(n, c)| $lib::note(n, c, &s));
        (s.shadows, values)
    }};
}
type ResultRow = (
    std::collections::BTreeMap<(String, String), (&'static str, contract_syntax::Span)>,
    [String; 8],
);
fn stock(file: &File) -> ResultRow {
    batch!(shadows, file)
}
fn candidate(file: &File) -> ResultRow {
    batch!(adapted, file)
}
fn main() {
    let source="fn sum(x: number) -> number = x\ncomponent App\n  state v = 0\n  action sortBy(key)\n    v = key\n  view\n    text \"ok\"\n";
    let mut file = parse(source).unwrap();
    let mut other = file.components[0].clone();
    other.name = "Child".into();
    let mut at = other.actions[0].clone();
    at.name = "at".into();
    other.actions.push(at);
    file.components.push(other);
    let arms: [fn(&File) -> ResultRow; 3] = [stock, stock, candidate];
    let expected = stock(&file);
    assert_eq!(candidate(&file), expected);
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut ns = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for _ in 0..if cfg!(trace) { 1 } else { 128 } {
                assert_eq!(f(black_box(&file)), expected);
            }
            ns[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "shadows arm {at} allocations {} bytes {} per batch",
                    after.0 - before.0,
                    after.1 - before.1
                );
            }
        }
        if i >= 3 {
            println!("{} {} {}", ns[0], ns[1], ns[2]);
        }
    }
}
