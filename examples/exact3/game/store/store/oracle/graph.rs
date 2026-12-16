// Appended to the unmodified fallback_contract fixture in scratch. The
// adapters and stock binary get the same seed and compare each transition.
#[test]
fn graph_transitions() {
    let limit: u32 = std::env::var("GRAPH_CASES").unwrap().parse().unwrap();
    let mut state = 0xc759113a_u32;
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for round in 0..limit {
        let mut s = unbound();
        let mut capture = None;
        for step in 0..12 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let op = state >> 28;
            // SAFETY: all accepted pairs are transparent over u32. Invalid
            // class and self binding refuse before any page can be lent.
            let answer = catch_unwind(AssertUnwindSafe(|| unsafe {
                match op {
                    0 => s.set_fallback::<Src, Dst>(),
                    1 => s.set_fallback::<Dst2, Dst>(),
                    2 => s.set_fallback::<Dst, Dst2>(),
                    3 => s.set_fallback::<Src2, Dst>(),
                    4 => s.set_fallback::<Src, Dst2>(),
                    5 => s.set_fallback::<Src2, Dst2>(),
                    6 => s.set_fallback::<Dst, Dst>(),
                    7 => s.set_fallback::<Src, Src2>(),
                    8 => capture = Some(s.capture()),
                    9 => capture = None,
                    10 => if let Some(c) = &capture { s = Store::open(c); },
                    11 => if let Some(c) = &capture { s.restore(c); },
                    12 => { s.spawn(Src(step)); },
                    13 => { s.spawn(Dst(state)); },
                    14 => { s.spawn(Src2(state)); },
                    _ => { s.spawn(Dst2(step)); }
                }
            }));
            let msg = answer.err().map(said).unwrap_or_default();
            let links = (0..4).map(|i| s.fallback(i)).collect::<Vec<_>>();
            println!("CHECK {round} {step} {op} {links:?} {} {msg:?}", s.len());
        }
    }
    std::panic::set_hook(hook);
}
