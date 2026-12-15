// Appended to the private module in a disposable copy. The reference bodies
// retain all original expressions including the debug-only visit amplifier.
include!("pack.rs");

fn record(row: serde_json::Value) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(std::env::var_os("LOOP_LOG").unwrap())
        .unwrap();
    let mut line = serde_json::to_vec(&(std::thread::current().name(), row)).unwrap();
    line.push(b'\n');
    file.write_all(&line).unwrap();
}

pub(super) fn next_counted(
    jobs: &[Job],
    pending: &[usize],
    active: &[usize],
    extra: bool,
    mut visit: impl FnMut() -> bool,
) -> Option<usize> {
    let mut probes = 0u64;
    let selected = stock_next_counted(jobs, pending, active, extra, || {
        probes += 1;
        visit()
    });
    let packet = Packet::jobs(jobs);
    record(serde_json::json!([
        "scan",
        packet.words,
        packet.names,
        packet.text,
        ids(pending),
        ids(active),
        extra,
        probes,
        selected.map(index).unwrap_or(u32::MAX),
        u64::MAX,
        u64::MAX - probes,
        0,
        true,
        probes
    ]));
    selected
}

pub(super) fn publisher_dependencies<'a>(
    rows: impl Iterator<Item = Option<&'a Unit>> + Clone,
) -> Vec<Vec<usize>> {
    let packet = Packet::publications(rows.clone());
    let edges = stock_publisher_dependencies(rows);
    record(serde_json::json!([
        "deps",
        packet.words,
        packet.names,
        packet.text,
        edges
    ]));
    edges
}

fn limited(jobs: &[Job], pending: &[usize], active: &[usize], extra: bool, credit: u64) {
    let mut requested = 0u64;
    stock_next_counted(jobs, pending, active, extra, || {
        requested += 1;
        true
    });
    let mut probes = 0u64;
    let selected = stock_next_counted(jobs, pending, active, extra, || {
        probes += 1;
        probes <= credit
    });
    let packet = Packet::jobs(jobs);
    record(serde_json::json!([
        "scan",
        packet.words,
        packet.names,
        packet.text,
        ids(pending),
        ids(active),
        extra,
        probes,
        selected.map(index).unwrap_or(u32::MAX),
        credit,
        credit.saturating_sub(probes),
        u32::from(probes > credit),
        true,
        requested
    ]));
}

fn fixture(writer: Option<&str>, reads: &[&str]) -> Option<Unit> {
    let mut unit = Unit::default();
    unit.publishes = writer.map(String::from);
    unit.prebuilt = reads.iter().copied().map(String::from).collect();
    Some(unit)
}

fn variations() {
    let j = Job::default();
    record(serde_json::json!([
        "defaults",
        Packet::jobs(&[j]).words,
        EARLY_TARGET
    ]));
    for rows in [
        vec![],
        vec![None],
        vec![fixture(Some(""), &[""])],
        vec![
            fixture(None, &["é", "x", "é"]),
            fixture(Some("x"), &[]),
            None,
            fixture(Some("é"), &["x"]),
            fixture(Some("x"), &["x"]),
        ],
        vec![
            fixture(Some("blue"), &[]),
            fixture(Some("blue2"), &["blue"]),
            fixture(Some("lime"), &["blue", "blue2", "lime"]),
        ],
    ] {
        publisher_dependencies(rows.iter().map(Option::as_ref));
    }
    for good in [vec![], vec!["blue"], vec!["blue", "blue"]] {
        let prefix = [fixture(Some("blue"), &good)];
        let known = stock_publisher_dependencies(prefix.iter().map(Option::as_ref));
        let mut missing = prefix;
        missing[0].as_mut().unwrap().prebuilt.push("blu".into());
        let rows = missing.iter().map(Option::as_ref);
        let p = Packet::publications(rows.clone());
        assert!(std::panic::catch_unwind(|| stock_publisher_dependencies(rows)).is_err());
        record(serde_json::json!(["deps", p.words, p.names, p.text, {"prefix": known[0]}]));
    }
    limited(&vec![Job::default(); 8], &[3, 0], &[], true, 1602);
    for name in [
        "simulator",
        "simulato",
        "simulator-",
        "early-target",
        "early-targe",
        "browser",
        "browse",
        "browsers",
        "Browser",
        "checkout",
        "",
        "é",
    ] {
        for slots in [0, 3, usize::MAX] {
            let j = Job {
                exclusive: vec!["x".into(), name.into()],
                simulator_slots: slots,
                pools: Pools {
                    simulator: slots.wrapping_add(2),
                    browser: 8,
                    early_target: 11,
                },
                ..Job::default()
            };
            let p = Packet::jobs(std::slice::from_ref(&j));
            record(serde_json::json!([
                "resource",
                p.words,
                p.names,
                p.text,
                name,
                j.pools.limit(name),
                j.slots(name),
                j.reserved_simulator_slots()
            ]));
        }
    }
    let job = |seconds| Job {
        seconds,
        ..Default::default()
    };
    let float = [
        f64::from_bits(0xfff8000000000001),
        f64::NEG_INFINITY,
        -2.0,
        -1.0,
        -0.0,
        0.0,
        1.0,
        f64::INFINITY,
        f64::from_bits(0x7ff0000000000001),
        f64::from_bits(0x7ff8000000000001),
        f64::from_bits(0x7ff8000000000002),
    ];
    for pair in float.windows(2) {
        let jobs = [job(pair[0]), job(pair[1]), job(pair[1])];
        for order in [[0, 1, 2], [2, 1, 0]] {
            limited(&jobs, &order, &[], false, 3);
        }
    }
    let jobs = [job(0.0), job(1.0)];
    for credit in [0, 1, 2, 3, 200, 201, 202, 401, 402, 403] {
        limited(&jobs, &[0, 1], &[], false, credit);
        limited(&jobs, &[0, 1], &[], true, credit);
    }
    for name in [
        "browser",
        "early-target",
        "simulator",
        "é",
        "other",
        "checkout",
    ] {
        for limit in 0..=4 {
            let mut j = Job {
                exclusive: vec![name.into(), name.into()],
                pools: Pools {
                    simulator: limit,
                    browser: limit,
                    early_target: limit,
                },
                ..Job::default()
            };
            let mut first = j.clone();
            first.simulator_slots = 2;
            let reader = Job {
                reads: vec![name.into()],
                ..Default::default()
            };
            j.quiet = false;
            let jobs = [first, j, reader, Job::default()];
            for (pending, active) in [
                (&[0][..], &[][..]),
                (&[1], &[0]),
                (&[0], &[1]),
                (&[1], &[2]),
                (&[2], &[0]),
                (&[3], &[0]),
                (&[2], &[2]),
            ] {
                limited(&jobs, pending, active, false, 1);
            }
        }
    }
    for resource in ["simulator", "early-target", "browser"] {
        for slots in 0..4 {
            let item = Job {
                exclusive: vec![resource.into()],
                simulator_slots: slots,
                pools: Pools {
                    simulator: 3,
                    browser: 2,
                    early_target: 1,
                },
                ..Job::default()
            };
            let mut reader = item.clone();
            reader.exclusive.clear();
            reader.reads.push(resource.into());
            let jobs = [item.clone(), item.clone(), item, reader];
            limited(&jobs, &[1], &[0], false, 1);
            limited(&jobs, &[1, 3], &[0, 2], false, 2);
            limited(&jobs, &[0], &[3], false, 1);
        }
    }
    let max = Job {
        exclusive: vec!["simulator".into()],
        simulator_slots: usize::MAX,
        pools: Pools {
            simulator: usize::MAX,
            ..Default::default()
        },
        ..Job::default()
    };
    let jobs = [max.clone(), max];
    assert!(
        std::panic::catch_unwind(|| { stock_next_counted(&jobs, &[0], &[1], false, || true) })
            .is_err()
    );
    let p = Packet::jobs(&jobs);
    record(serde_json::json!([
        "scan",
        p.words,
        p.names,
        p.text,
        [0],
        [1],
        false,
        1,
        u32::MAX,
        1,
        0,
        2,
        true,
        1
    ]));
}

#[test]
fn loop_boundaries() {
    variations();
    let mut rng = 0xe7ac73u64;
    let mut draw = |n: u64| {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((rng >> 32) % n) as usize
    };
    let names = [
        "checkout",
        "checkout2",
        "checkou",
        "browser",
        "simulator",
        "early-target",
        "é",
        "x",
        "y",
        "",
    ];
    for run in 0..96 {
        let mut jobs = vec![Job::default(); 1 + draw(6)];
        for j in &mut jobs {
            j.quiet = draw(12) == 1;
            j.publishes = draw(3) == 1;
            j.seconds = draw(5) as f64;
            for _ in 0..draw(4) {
                j.exclusive.push(names[draw(names.len() as u64)].into());
            }
            for _ in 0..draw(3) {
                j.reads.push(names[draw(names.len() as u64)].into());
            }
            j.simulator_slots = draw(4);
            j.pools = Pools {
                simulator: draw(4),
                browser: draw(4),
                early_target: draw(4),
            };
        }
        let split = draw(jobs.len() as u64 + 1);
        let pending: Vec<_> = (split..jobs.len()).rev().collect();
        let active: Vec<_> = (0..split).collect();
        next_counted(&jobs, &pending, &active, run % 7 == 0, || true);
    }
}
