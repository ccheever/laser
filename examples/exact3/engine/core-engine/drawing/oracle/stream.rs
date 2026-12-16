// The reference module and adapter receive identical Plan columns,
// issue/settle streams, read probes and requests to consume the ready set.
fn main() {
    let mut seed = 0x5eed1234cafe0011u64;
    let mut checked = 0;
    let mut settlements = 0;
    let mut wakes = 0;
    for pattern in 0..4 {
        let expr = [
            "a.value, b.value, k",
            "c.value, c.value, k",
            "k, k, k",
            "c.value, b.value, a.value",
        ][pattern];
        let source = SOURCE.replace("a.value, b.value, k", expr);
        let plan = contract::compile(&source).unwrap();
        for group in 0..2500 {
            let drawers: &[&str] = match group % 5 {
                0 => &["chart", "other"],
                1 => &["chart"],
                2 => &["unknown", "other"],
                3 => &["chart", "chart"],
                _ => &[],
            };
            let mut reference = original::Resources::new(&plan, drawers);
            let mut port = draw_resources::Resources::new(&plan, drawers);
            let ids = ["a", "b", "c"].map(|s| port.id(s));
            assert!(0 < ids[0] && ids[0] < ids[1] && ids[1] < ids[2]);
            assert_eq!(port.id("missing"), 0);
            for i in 0..100 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let ticket = match (seed >> 16) & 15 {
                    0 => u64::MAX,
                    t => t - 1,
                };
                let index = (seed >> 32) as usize;
                if seed >> 63 != 0 {
                    reference.settled(ticket);
                    port.settled(ticket);
                    settlements += 1;
                } else {
                    let target = ["a", "b", "c", "unknown", "π"][index % 5];
                    reference.issued(ticket, target);
                    port.issued(ticket, target);
                }
                let drawer = ["chart", "other", "unknown"][(index >> 5) % 3];
                reference.seed_bypass = seed & 4 != 0;
                port.seed_bypass = reference.seed_bypass;
                reference.seed_resource_reads = seed & 8 != 0;
                port.seed_resource_reads = reference.seed_resource_reads;
                let (stamp, block) = reference.status(drawer);
                assert_eq!(
                    (stamp, block.map_or(0, |s| port.id(s))),
                    port.status(drawer)
                );
                assert_eq!(reference.reads.get() as u64, port.reads.get());
                if seed & 7 == 0 || i == 99 {
                    let expected: Vec<_> = std::mem::take(&mut reference.ready)
                        .iter()
                        .map(|s| port.id(s))
                        .collect();
                    assert_eq!(expected, port.drain());
                    wakes += expected.len();
                }
                checked += 1;
            }
        }
    }
    assert!(settlements > 0 && wakes > 0);
    println!("{checked} {settlements} {wakes}");
}
