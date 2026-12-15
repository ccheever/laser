// A child of bindings in the benchmark-only copy. The original implementation
// and the adapter use separate plans and the same compiled bytecode.
use super::*;
use exact_plan::Value;

mod candidate {
    use super::*;
    include!("bindings_candidate_slots.rs");
    pub(super) mod constants {
        include!("bindings_candidate_constants.rs");
        pub(crate) fn run(plan: &Plan, code: Code) -> Option<Value> {
            evaluate(plan, code)
        }
    }
}

#[test]
fn compare_constant_batch() {
    let raw = contract::compile(
        "component App\n  state x = 1\n  derive twice = x + x\n  view\n    text `${twice}`\n",
    )
    .unwrap();
    let codes = [
        raw.slots[0].init,
        raw.derives[0].body,
        raw.bindings.iter().next().unwrap().expr,
    ];
    let sample = std::env::var("CONSTANT_SAMPLE").unwrap();
    let n: usize = std::env::var("CONSTANT_REPEATS").unwrap().parse().unwrap();
    let plan = Plan::new(&raw);
    let run = match sample.as_str() {
        "rust" => constants::evaluate,
        "k" => candidate::constants::run,
        _ => unreachable!(),
    };
    let mut digest = 37u64;
    let first = std::time::Instant::now();
    for _ in 0..n {
        for code in std::hint::black_box(codes) {
            let value = run(&plan, code).unwrap();
            let bits = match value {
                Value::Number(n) => n.to_bits(),
                _ => value
                    .as_str()
                    .unwrap()
                    .bytes()
                    .fold(0u64, |x, b| x.wrapping_mul(31) + u64::from(b)),
            };
            digest = digest.rotate_left(11).wrapping_mul(1099511628211) ^ std::hint::black_box(bits);
        }
    }
    println!(
        "CONSTANT_RESULT {} {} {}",
        first.elapsed().as_nanos(),
        digest,
        n * codes.len()
    );
}
