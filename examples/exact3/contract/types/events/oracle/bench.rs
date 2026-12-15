use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

macro_rules! make {
    ($lib:ident) => {{
        let params = [$lib::Ty::String, $lib::Ty::Unknown];
        move |j: usize| {
            let e = black_box(["input", "press", "scroll", "transformrelease"][j % 4]);
            let accepted = $lib::handler_accepts(e, 0, &params);
            let info = $lib::handler_signature(e);
            let fields = $lib::handler_parameters(e, Some("checkbox"));
            black_box(fields).len() as u64
                + black_box(info).map_or(0, |s| s.len() as u64)
                + u64::from(accepted)
        }
    }};
}
fn main() {
    sample("handler", make!(contract_types), make!(adapted_types));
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
            for k in 0..if cfg!(trace) { 4 } else { 4096 } {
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
