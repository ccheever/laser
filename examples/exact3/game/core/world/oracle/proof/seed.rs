
#[test]
fn proof_seed() {
    let mut random = 0x726f_6f74u32;
    for bad in [true, false] {
        let mut sim = start(bad);
        sim.prove_scratch(0).unwrap();
        for _ in 0..4 {
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            let budget = 1 + u64::from(random % 5);
            let at = sim.tick().0;
            match sim.prove_scratch(budget) {
                Ok(()) => assert!(!bad || at == 0 && budget == 1),
                Err(e) => {
                    assert!(bad);
                    assert_eq!(e.tick.0, at.max(1));
                    assert_eq!(sim.tick().0, e.tick.0 + 1);
                }
            }
        }
    }
}
