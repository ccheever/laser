fn timed<T>(count: usize, mut f: impl FnMut(usize) -> T) -> u128 {
    let start = Instant::now();
    for i in 0..count {
        black_box(f(black_box(i)));
    }
    start.elapsed().as_nanos()
}

fn pairs<T: Eq + std::fmt::Debug>(
    name: &str,
    count: usize,
    slots: usize,
    rust: impl Fn(usize) -> T,
    k: impl Fn(usize) -> T,
) {
    if let Ok(arm) = std::env::var("DERIVES_MEMORY") {
        if arm == format!("{name}/rust") {
            black_box(timed(count, &rust));
        } else if arm == format!("{name}/k") {
            black_box(timed(count, &k));
        }
        return;
    }
    for i in 0..slots {
        assert_eq!(rust(i), k(i), "{name} case {i}");
    }
    for i in 0..9 {
        let (r, t) = if i % 2 == 0 {
            (timed(count, &rust), timed(count, &k))
        } else {
            let t = timed(count, &k);
            (timed(count, &rust), t)
        };
        let noise = timed(count, &rust);
        println!("{name},{count},{i},{r},{t},{noise}");
    }
}

fn measure() {
    println!("workload,calls,round,rust_ns,k_ns,control_ns");
    pairs(
        "runtime",
        10000,
        4,
        |i| reference(i & 1 != 0, i & 2 != 0),
        |i| emit(i & 1 != 0, i & 2 != 0),
    );
    let plans = (0..64)
        .map(|flags| Plan {
            facts: Facts {
                covered_regions: Cell::new(flags & 32 != 0),
                flat_view: Cell::new(flags & 1 != 0),
                development: flags & 4 != 0,
            },
            flags,
            resource_pages: vec![()],
            reached: (0..13).collect(),
            selected: vec![0, 2, 12],
        })
        .collect::<Vec<_>>();
    pairs(
        "leaf",
        256,
        64,
        |i| {
            let plan = &plans[i % 64];
            leaf::runtime(plan, bindings::cache_declarations(plan).into()).unwrap()
        },
        |i| {
            let plan = &plans[i % 64];
            let mut dst = vec![0; 4096];
            let n = web_leaf_updates_emit(
                3,
                plan.flags,
                bindings::cache_declarations(plan).as_bytes(),
                &plan.selected,
                &mut [0],
                &mut dst,
            )
            .unwrap();
            dst.truncate(usize::try_from(n).unwrap());
            String::from_utf8(dst).unwrap()
        },
    );
    graph::measure();
    // Do not charge a different section for allocating the large fixture.
    if let Ok(arm) = std::env::var("DERIVES_MEMORY") {
        if !arm.starts_with("descending/") {
            return;
        }
    }
    let descending = (0..40_000).rev().map(|x| format!("{x:05}")).collect::<Vec<_>>();
    let packed = descending.concat();
    let spans = (0..40_000).flat_map(|i| [i * 5, 5]).collect::<Vec<u32>>();
    pairs("descending", 1, 1,
        |_| descending.iter().map(String::as_str).collect::<std::collections::BTreeSet<_>>()
            .into_iter().collect::<Vec<_>>(),
        |_| {
            let mut dst = vec![u32::MAX; descending.len()];
            let n = web_derives_inputs(packed.as_bytes(), &spans, &mut dst).unwrap();
            assert_eq!(n as usize, descending.len());
            dst.into_iter().map(|i| descending[i as usize].as_str()).collect::<Vec<_>>()
        },
    );
}
