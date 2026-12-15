use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

macro_rules! checker {
    ($lib:ident,$file:expr) => {{
        |_i: usize| {
            let result = $lib::check(black_box($file), |_| false).unwrap();
            let count = result.types.components[0].slots.len() as u64;
            black_box(result);
            count
        }
    }};
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let src = r#"
fn clampPct(x: number) -> number where 0..100:
  max(0, min(100, x))

component App:
  state raw: number = 42
  state pct: number where 0..100 = 10
  action setPct(v: number where 0..100):
    pct = v
  action apply:
    let limited = clampPct(raw)
    setPct(limited)
    if raw >= 0 && raw <= 100:
      pct = raw
    else:
      pct = limited
  view:
    text("value")
"#;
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
        let a = original::check(&file, |_| false).unwrap();
        let b = adapted::check(&file, |_| false).unwrap();
        let mut input = file.clone();
        if mode == "refused" {
            let v = &mut input.components[0].states[1].expr;
            *v = contract_syntax::Expr::Number(101., v.span());
        }
        let x = original::measure_facts(&input, &a);
        let y = adapted::measure_facts(&input, &b);
        assert_eq!(format!("{x:?}"), format!("{y:?}"));
        assert_eq!(x.len(), usize::from(mode == "refused"));
        sample(
            &mode,
            |_| black_box(original::measure_facts(black_box(&input), &a)).len() as u64,
            |_| black_box(adapted::measure_facts(black_box(&input), &b)).len() as u64,
        )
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
