use contract_syntax::{parse, File};
use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

macro_rules! arm {
    ($lib:ident, $file:expr) => {{
        let checked = $lib::check_all($file, false, |_| false, None).unwrap();
        let [c] = checked.types.components.as_slice() else {
            panic!("expected a single component");
        };
        assert_eq!(c.name, "App");
        assert_eq!(c.slots.len(), 32);
        assert!(c.slots.iter().all(|t| *t == $lib::Ty::Number));
        assert_eq!(c.actions.len(), 16);
        assert!(c.actions.iter().all(|p| p == &[$lib::Ty::Number]));
        black_box(checked);
    }};
}

fn main() {
    if let Some(path) = std::env::args_os().nth(1) {
        return compare_refinements(path.as_ref());
    }
    let mut source = String::from("component App\n");
    for i in 0..32 {
        writeln!(&mut source, "  state s{i} = {i}").unwrap();
    }
    for i in 0..16 {
        let j = i + 16;
        writeln!(
            &mut source,
            "  action a{i}(p: number)\n    s{i} = p\n    s{j} = s{i}"
        )
        .unwrap();
    }
    source.push_str("  view\n    text \"ok\"\n");
    let file = parse(&source).unwrap();
    let stock = |f: &File| arm!(contract_types, f);
    let adapted = |f: &File| arm!(adapted_types, f);
    let arms: [fn(&File); 3] = [stock, stock, adapted];
    let a = contract_types::check_all(&file, false, |_| false, None).unwrap();
    let b = adapted_types::check_all(&file, false, |_| false, None).unwrap();
    assert_eq!(
        format!("{:?}", a.types.components),
        format!("{:?}", b.types.components)
    );
    drop((a, b));

    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut samples = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for _ in 0..if cfg!(trace) { 1 } else { 64 } {
                f(black_box(&file));
            }
            samples[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "checker arm {at} allocations {} bytes {} per check",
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

mod refinement_inputs;
fn compare_refinements(path: &std::path::Path) {
    macro_rules! check {
        ($lib:ident) => {
            refinement_inputs::cases(path, |file| {
                match $lib::check_all(file, false, |_| false, None) {
                    Ok(v) => format!("ok {:?}", v.types.components),
                    Err(errors) => format!("refused {errors:?}"),
                }
            })
        };
    }
    let a = check!(contract_types);
    let b = check!(adapted_types);
    assert_eq!(a, b);
    for row in a.lines() {
        println!("{}", row.split_whitespace().next().unwrap())
    }
}
