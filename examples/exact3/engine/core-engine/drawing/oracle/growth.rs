use std::time::Instant;

fn main() {
    let source: exact_plan::Plan = contract::compile(SOURCE).unwrap().into();
    let unused = source.strings.iter().position(|v| v == "other").unwrap();
    println!("outstanding,extra_bytes,rust_build_ns,k_build_ns,rust_calls_ns,k_calls_ns");
    for (count, extra) in [(2000, 0), (20000, 0), (80000, 0), (2000, 1_000_000)] {
        let mut plan = source.clone();
        if extra != 0 {
            plan.strings.set(unused, &"x".repeat(extra));
        }
        let start = Instant::now();
        let mut stock = original::Resources::new(&plan, &["chart"]);
        let rust_build = start.elapsed().as_nanos();
        let start = Instant::now();
        let mut port = draw_resources::Resources::new(&plan, &["chart"]);
        let k_build = start.elapsed().as_nanos();
        let start = Instant::now();
        for t in 0..count {
            stock.issued(t, "a");
        }
        for t in 0..count {
            stock.settled(t);
        }
        let expected = stock.status("chart");
        let rust_calls = start.elapsed().as_nanos();
        let start = Instant::now();
        for t in 0..count {
            port.issued(t, "a");
        }
        for t in 0..count {
            port.settled(t);
        }
        let answer = port.status("chart");
        let k_calls = start.elapsed().as_nanos();
        assert_eq!(answer, (expected.0, expected.1.map_or(0, |s| port.id(s))));
        assert_eq!(answer, (count, 0));
        assert_eq!(
            port.drain(),
            stock.ready.iter().map(|s| port.id(s)).collect::<Vec<_>>()
        );
        println!("{count},{extra},{rust_build},{k_build},{rust_calls},{k_calls}");
    }
}
