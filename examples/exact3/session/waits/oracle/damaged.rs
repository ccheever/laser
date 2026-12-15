// The original Plan decoder remains available to other users of exact-plan.
// Exercise the separate wait codec on the same bytes, including refusals.
fn damaged() {
    let p = exact_plan::builder::PlanBuilder::new(0, 0)
        .finish()
        .unwrap();
    let original = p.encode();
    assert_eq!(wait_wire::encode(&p), original);
    let mut bytes = original.clone();
    let mut seed = 42_u64;
    let mut total = 0;
    let mut accepted = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let len = match i % 10 {
            0 => bytes.len(),
            1 => (seed >> 32) as usize % bytes.len(),
            _ => (seed >> 32) as usize % 65,
        };
        let ix = seed as usize % len.max(1);
        if i % 1000 != 0 {
            bytes[ix] ^= (seed >> 48) as u8;
        }
        let s = &bytes[..len];
        match (Plan::decode(s), wait_wire::decode(s)) {
            (Err(e), Err(actual)) => assert_eq!(e.to_string(), actual, "{i} {len} {ix} {s:?}"),
            (Ok(r), Ok(k)) => {
                assert_eq!(r.encode(), wait_wire::encode(&k));
                accepted += 1;
            }
            _ => panic!("plan disagreement at {i} {len} {ix} {s:?}"),
        }
        total += 1;
        bytes[ix] = original[ix];
    }
    assert!(accepted >= 1000 && accepted < 1_000_000);
    println!("{total} {accepted}");
}
