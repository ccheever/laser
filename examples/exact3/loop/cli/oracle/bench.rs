use std::{cmp::Reverse, collections::HashMap, hint::black_box, time::Instant};
#[path = "abi/cli.rs"]
mod k;
include!("rank.rs");
include!("stock.rs");

fn main() {
    let names: Vec<_> = (0..31).map(|i| format!("unit-{i:02}")).collect();
    let attempts = || {
        names
            .iter()
            .chain(&names[..1])
            .enumerate()
            .map(|(i, name)| {
                (
                    name.as_str(),
                    UnitCost {
                        total_ms: 10 + i as u64,
                        prerequisite_steps_ms: 2,
                        estimated_waiting_ms: 1,
                    },
                )
            })
    };
    let convert = |(s, c): (&str, UnitCost)| {
        (
            s.to_owned(),
            c.total_ms,
            c.prerequisite_steps_ms,
            c.estimated_waiting_ms,
        )
    };
    assert_eq!(
        stock_rank(attempts()).map(convert).collect::<Vec<_>>(),
        largest_unit_costs(attempts())
            .map(convert)
            .collect::<Vec<_>>()
    );
    let mode = std::env::args().nth(1).unwrap();
    let batch = |native| {
        let start = Instant::now();
        for _ in 0..5000 {
            if native {
                black_box(stock_rank(black_box(attempts())).collect::<Vec<_>>());
            } else {
                black_box(largest_unit_costs(black_box(attempts())).collect::<Vec<_>>());
            }
        }
        start.elapsed().as_nanos()
    };
    if mode == "both" {
        println!("sample,first,batch,rust_ns,k_ns,repeat_rust_ns");
        for i in 0..9 {
            let first = i % 2 == 0;
            let (a, b) = (batch(first), batch(!first));
            let (r, k) = if first { (a, b) } else { (b, a) };
            println!(
                "{i},{},5000,{r},{k},{}",
                if first { "Rust" } else { "K" },
                batch(true)
            );
        }
    } else {
        println!("{}", batch(mode == "rust"));
    }
}
