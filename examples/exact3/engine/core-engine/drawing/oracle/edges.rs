// Repeated prefixes, NUL, equivalent-looking Unicode and colliding
// names. A small page budget forces multi-page and split-word loans.
fn main() {
    let mut plan: exact_plan::Plan = contract::compile(SOURCE).unwrap().into();
    let ids = ["a", "b", "c", "chart", "other"]
        .map(|s| plan.strings.iter().position(|x| x == s).unwrap());
    let pool = [
        "",
        "a",
        "b",
        "c",
        "A",
        "Z",
        "ab",
        "a\0",
        "é",
        "e\u{301}",
        "\u{10ffff}",
        "\u{7f}",
        "π",
        "chart",
        "other",
        "zz",
        "\u{fffd}",
        "aa",
        "a b",
        "k",
        "long____π",
        "long____πx",
        "long____πxx",
    ];
    let mut state = 0x5eed04fd12345678u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state >> 32
    };
    let mut seen = 0;
    let mut blocked = 0;
    let mut wakes = 0;
    for case in 0..25000 {
        let mut keys = ["a", "b", "c", "chart", "other"];
        for i in 0..5 {
            if case % 3 != 0 {
                keys[i] = pool[next() as usize % pool.len()];
            }
            plan.strings.set(ids[i], keys[i]);
        }
        let drawers = [keys[3], keys[4], pool[next() as usize % pool.len()]];
        let roster = &drawers[..case % 4];
        let mut stock = original::Resources::new(&plan, roster);
        let mut port = draw_resources::Resources::with_width(&plan, roster, 8);
        let ranks = keys.map(|k| port.id(k));
        for i in 0..5 {
            assert_ne!(ranks[i], 0, "{case} {keys:?}");
            for j in 0..5 {
                assert_eq!(
                    keys[i].cmp(keys[j]),
                    ranks[i].cmp(&ranks[j]),
                    "{case} {keys:?}"
                );
            }
        }
        for step in 0..40 {
            let code = next();
            let ticket = match code % 8 {
                1 => u64::MAX,
                t => t,
            };
            if code & 256 == 0 {
                let target = keys[(code as usize >> 10) % 5];
                stock.issued(ticket, target);
                port.issued(ticket, target);
            } else {
                stock.settled(ticket);
                port.settled(ticket);
            }
            stock.seed_bypass = code & 16 != 0;
            port.seed_bypass = stock.seed_bypass;
            stock.seed_resource_reads = code & 32 != 0;
            port.seed_resource_reads = stock.seed_resource_reads;
            let name = keys[(code as usize >> 14) % 5];
            let (stamp, block) = stock.status(name);
            let actual = port.status(name);
            assert_eq!(
                actual,
                (stamp, block.map_or(0, |s| port.id(s))),
                "case {case} step {step} {keys:?} {code}"
            );
            assert_eq!(
                stock.reads.get() as u64,
                port.reads.get(),
                "case {case} step {step}"
            );
            blocked += usize::from(block.is_some());
            let ready = std::mem::take(&mut stock.ready);
            assert_eq!(
                port.drain(),
                ready.iter().map(|s| port.id(s)).collect::<Vec<_>>(),
                "case {case} step {step} {keys:?}"
            );
            wakes += ready.len();
            seen += 1;
        }
    }
    assert!(wakes > 0 && blocked > 0);
    println!("{seen} {blocked} {wakes}");
}
