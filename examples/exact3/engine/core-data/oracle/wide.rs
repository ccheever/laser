
// Same pinned parser and the same bytes. Keep setup and the refusal probe
// outside the paired timings. Vary the first side on each round.
#[test]
fn cd_generated_wide() {
    extern crate cd_bridge as k;
    use std::hint::black_box;
    use std::time::Instant;
    let b = exact_plan::builder::PlanBuilder::new(0, 0);
    let rust = |s: &str| host_facts::validate_surface_record(b.plan(), "missing", s);
    let laser = |s: &str| k::cd_surface_object(s.as_bytes()).unwrap();
    for n in [2_000, 20_000] {
        let keys = (0..n).map(|i| format!(r#""k{i}":{i}"#)).collect::<Vec<_>>().join(",");
        let text = format!("{{{keys}}}");
        let duplicate = format!(r#"{{{keys},"\u006b0":0}}"#);
        assert!(rust(&text) && laser(&text));
        assert!(!rust(&duplicate) && !laser(&duplicate));
        let measure = |test: &dyn Fn(&str) -> bool| {
            let t = Instant::now();
            assert!(test(black_box(&text)));
            t.elapsed().as_nanos()
        };
        for round in 0..9 {
            let (r, k) = if round % 2 == 0 {
                (measure(&rust), measure(&laser))
            } else {
                let k = measure(&laser);
                (measure(&rust), k)
            };
            println!("CD_WIDE {n} {} {round} {r} {k}", text.len());
        }
    }
}
