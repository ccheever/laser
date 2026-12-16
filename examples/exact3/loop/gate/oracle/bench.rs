#[test]
fn lo_gate_bench() {
    let data: Vec<(String, String, u64, u64, bool)> =
        serde_json::from_slice(&fs::read(std::env::var("LO_GATE_VECTORS").unwrap()).unwrap()).unwrap();
    let misses: Vec<_> = data.into_iter().map(|(_, unit, observed_ms, measured_ms, _)| BudgetMiss {
        unit, observed_ms, measured_ms, budget_ms: 200, deps_files: 0, confirmation: None,
    }).collect();
    let sample = |k: bool| {
        let mut count = 0;
        let start = Instant::now();
        for _ in 0..10000 {
            for m in &misses {
                let m = std::hint::black_box(m);
                let stale = if k {
                    lo_abi::lo_gate_stale(m.unit.as_bytes(),m.observed_ms,m.measured_ms).unwrap()
                } else {
                    m.stale_declaration()
                };
                count += usize::from(stale);
            }
        }
        (count, start.elapsed().as_nanos())
    };
    let mut pairs = Vec::new();
    for i in 0..10 {
        let a = sample(i%2==0);
        let b = sample(i%2!=0);
        assert_eq!(a.0,b.0);
        if i>0 { pairs.push(if i%2==0 { (b.1,a.1) } else { (a.1,b.1) }); }
    }
    let mut usage = unsafe { std::mem::zeroed::<libc::rusage>() };
    assert_eq!(unsafe { libc::getrusage(libc::RUSAGE_SELF,&mut usage) },0);
    let scale = if cfg!(target_os="macos") { 1 } else { 1024 };
    println!("GATE_BENCH {}",serde_json::json!({"calls": misses.len()*10000,
        "rust_k_ns": pairs,"combined_peak_rss_bytes": usage.ru_maxrss * scale}));
}
