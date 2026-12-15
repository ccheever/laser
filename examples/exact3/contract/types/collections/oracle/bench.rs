use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

macro_rules! count {
    ($lib:ident,$file:expr) => {{
        let rows = [
            $file.collections()[0].clone(),
            $file.collections()[0].clone(),
        ];
        move |i: usize| {
            let err = $lib::collection_count_error(black_box(&rows[..i % 3]).iter());
            assert_eq!(err.is_some(), i % 3 == 2);
            black_box(err).map_or(0, |(e, _)| e.message.len() as u64)
        }
    }};
}
macro_rules! lookup {
    ($lib:ident,$file:expr) => {{
        let app = $lib::check($file, |_| false).unwrap();
        let site = app.expanded.root.actions[0].body[0].span();
        let keys = [site, contract_syntax::Span::point(99, 3)];
        move |i: usize| {
            let v = app.types.shapes.named_origin_add(black_box(keys[i % 2]));
            assert_eq!(v, i % 2 == 0);
            v as u64
        }
    }};
}
macro_rules! check {
    ($lib:ident,$file:expr) => {{
        |_i: usize| {
            let checked = $lib::check(black_box($file), |_| false).unwrap();
            let site = checked.expanded.root.actions[0].body[0].span();
            assert!(checked.types.shapes.named_origin_add(site));
            black_box(checked);
            site.line as u64
        }
    }};
}
fn main() {
    let file=contract_syntax::parse("type Note = {\n  id: string\n  title: string }\ncollection notes: Note key id origin:\n  order (id)\ncomponent Notes\n  action save\n    write saved = notes.add(Note(title=\"b\"))\n  view\n    list virtualized=true height=384 estimated-item-height=48\n      for n in notes\n        text n.title\n").unwrap();
    match std::env::args().nth(1).as_deref() {
        Some("origin-add") => sample(
            "origin-add",
            lookup!(contract_types, &file),
            lookup!(adapted_types, &file),
        ),
        Some("checker-collections") => sample(
            "checker-collections",
            check!(contract_types, &file),
            check!(adapted_types, &file),
        ),
        _ => sample(
            "collection-count",
            count!(contract_types, file),
            count!(adapted_types, file),
        ),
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
            for k in 0..if cfg!(trace) {
                4
            } else if _name == "checker-collections" {
                64
            } else {
                4096
            } {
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
