use std::fmt::Write;
use std::time::Instant;

fn main() {
    for (entry, header, item) in [
        ("routes_decl", "routes App:", "r# \"/r#\" Page"),
        ("sequence", "sequence s mount:\n  play(tracks", ", opt#=1"),
        ("task", "task t mount:\n  every(1, act", ", opt#=1"),
        ("resource", "resource r = fetch() with x", ", x#"),
        ("component", "component App:", "state x# = 1"),
        ("action_body", ":", "x# = 1"),
        ("property_decl", "always \"test\":", "expect x#"),
    ] {
        let mut last = None;
        for n in [250, 500, 1000, 2000, 4000] {
            let mut s = header.to_string();
            for i in 0..n {
                if !item.starts_with(',') {
                    s.push_str("\n  ");
                }
                write!(s, "{}", item.replace('#', &i.to_string())).unwrap();
            }
            if matches!(entry, "task" | "sequence") {
                s.push(')');
            }
            s.push('\n');
            let start = Instant::now();
            let rust = cs_capture::parser::observe(entry, &s, 0);
            let rust_time = start.elapsed();
            assert!(rust.starts_with("Ok("), "{entry}: {}", &rust[..rust.len().min(180)]);
            adapted::parser::take_work();
            let start = Instant::now();
            let k = adapted::parser::observe(entry, &s, 0);
            let k_time = start.elapsed();
            assert!(rust == k, "{entry} scale mismatch at {n}");
            let (packed, steps, calls) = adapted::parser::take_work();
            // The sequence child returns the entire play expression.
            // Other workloads request a separate child per item.
            let minimum_calls = if entry == "sequence" { 2 } else { n };
            assert!(packed > 0 && steps > 0 && calls >= minimum_calls);
            // The arena doubles on exhaustion. An exact doubling can cross
            // an extra resize, so bound total replay by a linear budget.
            assert!(steps <= 8 * packed, "{entry} {n}: {steps} steps for {packed} tokens");
            if let Some((a, c)) = last {
                for (prev, next) in [(a, packed), (c, calls)] {
                    assert!(
                        next <= prev * 2 + 32,
                        "{entry} {n}: work more than doubled ({prev} to {next})"
                    );
                }
            }
            last = Some((packed, calls));
            println!(
                "Scale {entry} {n} rust_us={} k_us={} packed={packed} steps={steps} calls={calls}",
                rust_time.as_micros(),
                k_time.as_micros()
            );
        }
    }
}
