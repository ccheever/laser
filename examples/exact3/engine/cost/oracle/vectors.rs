use exact_engine_cost::*;
use serde_json::json;

fn main() {
    // Window marginal fixtures and the sample widths used by seed_ratio and cell.
    let fixture = include_str!("../src/window_tests.rs");
    let input = fixture
        .split("marginal_law(\"input\", [")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap();
    let mut cases = vec![
        input
            .split(", ")
            .map(|x| x.parse::<u64>().unwrap())
            .collect(),
        vec![0],
        vec![0, u64::MAX],
        vec![4, 1, 4],
    ];
    let mut seed = 0xc05e5eed_u64;
    for n in [7, 9, 5, 8, 10, 11, 12, 32] {
        cases.push(
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    seed
                })
                .collect(),
        );
    }
    for xs in cases {
        println!("{}", json!(["median", xs, median(xs.clone())]));
    }
}
