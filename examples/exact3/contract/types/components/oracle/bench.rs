use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

macro_rules! checker {
    ($lib:ident,$file:expr) => {{
        |_i: usize| {
            let result = $lib::check(black_box($file), |_| false).unwrap();
            let count = result.types.components[0].derives.len() as u64;
            black_box(result);
            count
        }
    }};
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let mut src = String::from("component App\n  state count = 0\n");
    for i in (1..=12).rev() {
        let prev = if i == 1 {
            if mode == "cycle" {
                "d12".to_string()
            } else {
                "count".to_string()
            }
        } else {
            format!("d{}", i - 1)
        };
        src.push_str(&format!("  derive d{i} = {prev}\n"));
    }
    src.push_str("  view\n    text \"ok\"\n");
    let file = contract_syntax::parse(&src).unwrap();
    if mode.starts_with("checker") {
        let a = contract_types::check(&file, |_| false).unwrap();
        let b = adapted::check(&file, |_| false).unwrap();
        assert_eq!(
            format!("{:?}", a.types.components),
            format!("{:?}", b.types.components)
        );
        sample(
            &mode,
            checker!(contract_types, &file),
            checker!(adapted, &file),
        );
        return;
    }
    #[cfg(not(joined))]
    {
        let c = &file.components[0];
        let a = original::measure_component(c, &original::Types::default());
        let b = adapted::measure_component(c, &adapted::Types::default());
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
        assert_eq!(a.1.is_empty(), mode != "cycle");
        macro_rules! section {
            ($lib:ident) => {{
                let t = $lib::Types::default();
                move |_: usize| {
                    let (ct, errors) = black_box($lib::measure_component(black_box(c), &t));
                    (ct.derives.len() + errors.len()) as u64
                }
            }};
        }
        sample(&mode, section!(original), section!(adapted))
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
            } else if _name.starts_with("checker") {
                64
            } else {
                256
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
