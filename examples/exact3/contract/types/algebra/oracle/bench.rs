use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

macro_rules! make {
    ($lib:ident) => {{
        use $lib::{Shapes, Ty};
        let shapes = Shapes::default();
        let mut types = Vec::new();
        for n in [0, 1, 8, 63] {
            let mut t = Ty::BoundedList(Box::new(Ty::Number), 11);
            for _ in 0..n {
                t = Ty::Option(Box::new(t));
            }
            types.push(t);
        }
        move |j: usize| {
            let t = black_box(&types[j % 4]);
            black_box(&shapes).depth(t) as u64
                + u64::from(t.contains_list_maximum())
                + u64::from(t.list_maximum().unwrap_or_default())
        }
    }};
}
macro_rules! merge {
    ($lib:ident) => {{
        use $lib::Ty;
        let types = [
            Ty::Number,
            Ty::Enum(vec!["blue".into(), "rouge".into(), "茶".into()]),
            Ty::from_roster("list<Entry>"),
            Ty::Option(Box::new(Ty::from_roster("Geometry"))),
        ]
        .map(|t| Ty::BoundedList(Box::new(t), 9));
        let rhs = Ty::BoundedList(Box::new(Ty::Unknown), 4);
        move |j: usize| {
            let t = black_box(&types[j % 4]);
            let joined = t.concatenated(black_box(&rhs)).unwrap();
            let flat = joined.flattened();
            let yes = t.matches_roster(black_box("list<number>"));
            let s = joined.to_string();
            black_box(s).len() as u64 + u64::from(yes) + u64::from(black_box(flat).is_some())
        }
    }};
}
fn main() {
    if std::env::args().nth(1).is_some() {
        sample(
            "list-and-roster",
            merge!(contract_types),
            merge!(adapted_types),
        )
    } else {
        sample("depth", make!(contract_types), make!(adapted_types))
    }
}
fn sample(_name: &str, stock: impl Fn(usize) -> u64, adapted: impl Fn(usize) -> u64) {
    let arms: [&dyn Fn(usize) -> u64; 3] = [&stock, &stock, &adapted];
    for j in 0..4 {
        assert_eq!(stock(j), adapted(j));
    }
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut samples = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for k in 0..if cfg!(trace) { 4 } else { 65536 } {
                black_box(f(k));
            }
            samples[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "{_name} arm {at} allocations {} bytes {} per four calls",
                    after.0 - before.0,
                    after.1 - before.1
                );
            }
        }
        if i >= 3 {
            println!("{} {} {}", samples[0], samples[1], samples[2]);
        }
    }
}
