// Exercise the two compiled copies of the adapter against the original
// Rust module. In the answer controls a binding changes its result only
// after a successful K call. A Rust fallback would mask that discrepancy.
fn queries() {
    let args: Vec<_> = std::env::args().collect();
    let route = &args[2];
    let target = args.get(3).map(String::as_str).unwrap_or("");
    let fallback = args.get(4).map(String::as_str) == Some("rust");
    let mut total = 0;
    let mut results = [0; 5];
    let mut positive = [0; 4];
    let mut negative = [0; 4];
    let mut seed = 0x6136cf7e24b79d05u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };

    macro_rules! compare {
        ($name:ident, $actual:expr, $expected:expr) => {{
            let actual = $actual;
            let expected = $expected;
            let selected = target == stringify!($name);
            let answer = if selected && fallback {
                &expected
            } else {
                &actual
            };
            if selected && answer != &expected {
                panic!("detected {} mismatch at query {total}", target);
            }
            assert_eq!(answer, &expected, "{} query {total}", stringify!($name));
            total += 1;
            expected
        }};
    }
    let padding = "x".repeat(1600);
    macro_rules! exercise {
        ($module:ident) => {{
            use crate::$module as k;
            for (ram, disk) in [
                (0, 0),
                (1, 1),
                (1, 2),
                (1, 3),
                (2, 300),
                (3, 800),
                (1, 1600),
                (4, 5000),
                (2, DISK_CAP_BYTES),
                (8, 20000),
            ] {
                let mut stock = AbandonedStore::new(ram, disk);
                let mut adapter = k::AbandonedStore::new(ram, disk);
                let mut previous = make_entry(99, 99, "").capability;
                for i in 0..120 {
                    let t = [0, 1, 2, u64::MAX][next() as usize % 4];
                    let g = [0, 1, 2, u64::MAX][next() as usize % 4];
                    let mut e = make_entry(t, g, if i % 7 == 0 { &padding } else { "x" });
                    e.capability.kind = [
                        Kind::OneShot,
                        Kind::Subscription,
                        Kind::Durable(Recovery::Idempotent),
                        Kind::Durable(Recovery::Unknown),
                    ][next() as usize % 4];
                    e.capability.session = [0, 42, u64::MAX][next() as usize % 3];
                    if i % 3 == 0 {
                        e.why.from = None;
                    }
                    if i % 5 == 0 {
                        e.why.settled = None;
                    }
                    let current = e.capability.clone();
                    adapter.insert(k::Abandoned {
                        capability: current.clone(),
                        why: e.why.clone(),
                    });
                    stock.insert(e);
                    let mut wrong = previous.clone();
                    wrong.owner ^= 1;
                    let mut probe = current.clone();
                    probe.ticket = [0, 1, 2, u64::MAX][next() as usize % 4];
                    probe.generation = [0, 1, 2, u64::MAX][next() as usize % 4];
                    for c in [&current, &previous, &wrong, &probe] {
                        let (t, g) = (c.ticket, c.generation);
                        let ticket = compare!(
                            has_ram_ticket,
                            adapter.has_ram_ticket(t),
                            stock.has_ram_ticket(t)
                        );
                        let ram = compare!(
                            get_ram,
                            adapter.get_ram(t, g).map(|x| (&x.capability, &x.why)),
                            stock.get_ram(t, g).map(|x| (&x.capability, &x.why))
                        );
                        let evicted = compare!(
                            is_evicted_holder,
                            adapter.is_evicted_holder(c),
                            stock.is_evicted_holder(c)
                        );
                        let reference = compare!(
                            has_reference,
                            adapter.has_reference(t, g),
                            stock.has_reference(t, g)
                        );
                        for (j, answer) in [ticket, ram.is_some(), evicted, reference]
                            .into_iter()
                            .enumerate()
                        {
                            if answer {
                                positive[j] += 1;
                            } else {
                                negative[j] += 1;
                            }
                        }
                        for gen in [Some(g), None] {
                            let got = match adapter.lookup_why(t, gen) {
                                k::AbandonedLookup::Found(x) => AbandonedLookup::Found(x),
                                k::AbandonedLookup::Expired(x) => AbandonedLookup::Expired(x),
                                k::AbandonedLookup::NotFound => AbandonedLookup::NotFound,
                                k::AbandonedLookup::SpillUnreadable => {
                                    AbandonedLookup::SpillUnreadable
                                }
                            };
                            let result = compare!(lookup_why, got, stock.lookup_why(t, gen));
                            let index = match result {
                                AbandonedLookup::Found(_) => 0,
                                AbandonedLookup::Expired(x) => 1 + usize::from(x.uncertain),
                                AbandonedLookup::SpillUnreadable => 3,
                                AbandonedLookup::NotFound => 4,
                            };
                            results[index] += 1;
                        }
                    }
                    previous = current;
                }
            }
        }};
    }
    match route.as_str() {
        "ordinary" => exercise!(ordinary),
        "paged" => exercise!(paged),
        _ => panic!("unknown route"),
    }
    assert!(target.is_empty(), "K answer ignored for {target}");
    assert!(
        positive
            .into_iter()
            .chain(negative)
            .chain(results)
            .all(|n| n > 0),
        "{positive:?} {negative:?} {results:?}"
    );
    let [found, certain, uncertain, lost, missing] = results;
    println!("queries={total} found={found} certain={certain} uncertain={uncertain} lost={lost} missing={missing}");
}
