#[cfg(not(joined))]
use contract_syntax::{ast::vnext::MatchPattern, Span};
use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

macro_rules! checker {
    ($lib:ident,$file:expr) => {{
        |_i: usize| {
            let result = $lib::check(black_box($file), |_| false).unwrap();
            let count = result.types.components[1].props.len() as u64;
            black_box(result);
            count
        }
    }};
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let mut src = String::from("component App\n  provide\n    flag = true\n  view\n    column\n");
    for _ in 0..16 {
        src.push_str("      Consumer()\n")
    }
    src.push_str("component Consumer\n  inject\n    flag: bool\n  view\n    text \"ok\"\n");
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
        let at = Span::at(1, 1, 1, 1);
        if mode == "provide" {
            macro_rules! provider {
                ($lib:ident) => {{
                    let types = $lib::check(&file, |_| false).unwrap().types;
                    let scope = types.component_scope(&file.components[0], &types.components[0]);
                    let input = &file;
                    move |_: usize| {
                        black_box($lib::measure_providers(black_box(input), &types, &scope))
                            .unwrap();
                        0
                    }
                }};
            }
            sample(&mode, provider!(original), provider!(adapted));
            return;
        }
        let mut keys = (0..12).map(|i| format!("word{i}")).collect::<Vec<_>>();
        if mode == "reject" {
            keys[11] = keys[0].clone()
        }
        let args = &MatchPattern::StrLits(keys);
        macro_rules! section {
            ($lib:ident) => {{
                let s = $lib::Shapes::default();
                let valid = mode != "reject";
                move |_: usize| {
                    let r = $lib::measure_arm(black_box(args), &s, at);
                    assert_eq!(r.is_ok(), valid);
                    black_box(r).err().map_or(0, |e| e.message.len() as u64)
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
