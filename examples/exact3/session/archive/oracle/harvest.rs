use std::hint::black_box;

fn probes(c: &CapabilityInfo) -> [u32; 6] {
    let (a, b) = FixedBloom::<HOLDER_BLOOM_WORDS>::hashes(&holder_key(c));
    std::array::from_fn(|i| {
        (a.wrapping_add(b.wrapping_mul(i as u64)) % (64 * HOLDER_BLOOM_WORDS as u64)) as u32
    })
}

fn keys() -> Vec<CapabilityInfo> {
    let mut keys = Vec::new();
    for (ticket, generation) in [
        (1, 10),
        (1, 15),
        (5500, 55000),
        (4000, 40000),
        (1, 1),
        (1000, 1000),
        (8000, 8000),
        (7, 1),
        (7, 2),
        (8, 3),
        (9, 3),
        (8, 1),
        (9, 1),
        (11, 1),
        (12, 1),
        (0, 0),
        (u64::MAX, u64::MAX),
    ] {
        let mut c = make_entry(ticket, generation, "").capability;
        if ticket == generation {
            c.owner = ticket;
        }
        keys.push(c);
    }
    let mut state = 0x3041867123u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state
    };
    for _ in 0..24 {
        let kind = [
            Kind::OneShot,
            Kind::Subscription,
            Kind::Durable(Recovery::Idempotent),
            Kind::Durable(Recovery::Unknown),
        ][next() as usize % 4];
        keys.push(CapabilityInfo {
            session: next(),
            owner: next(),
            ticket: next(),
            generation: next(),
            kind,
        });
    }
    keys
}

fn bench() {
    let cases = keys();
    let mut checksum = 0u64;
    let k = std::env::args().nth(2).unwrap() == "k";
    let start = std::time::Instant::now();
    for _ in 0..5000 {
        for c in &cases {
            let c = black_box(c);
            let mut bits = [0; 6];
            if k {
                assert!(ffi::ses_archive_probes(
                    c.session,
                    c.owner,
                    c.ticket,
                    c.generation,
                    u32::from(kind_tag(c.kind) - 1),
                    &mut bits
                )
                .unwrap());
            } else {
                bits = probes(c);
            }
            checksum += black_box(bits).iter().copied().sum::<u32>() as u64;
        }
    }
    let elapsed = start.elapsed().as_nanos();
    let peak = fs::read_to_string("/proc/self/status").unwrap_or_default();
    let kib = peak
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("0");
    println!("{elapsed} {checksum} {} {kib}", 5000 * cases.len());
}

pub fn run() {
    if std::env::args().nth(1).as_deref() == Some("queries") {
        return queries();
    }
    if std::env::args().nth(1).as_deref() == Some("pages") {
        return page_comparison();
    }
    if std::env::args().nth(1).as_deref() == Some("generated") {
        return generated();
    }
    if std::env::args().nth(1).as_deref() == Some("bulk") {
        return bulk();
    }
    if std::env::args().nth(1).is_some() {
        return bench();
    }
    traces();
    audit_boundaries();
    resident_vectors();
    codec_vectors();
    for (i, c) in keys().iter().take(6).enumerate() {
        let pair = expired_pair_key(c.ticket, c.generation);
        let ticket = c.ticket.to_le_bytes();
        for (exact, key) in [(true, &pair[..]), (false, &ticket[..])] {
            let (a, b) = FixedBloom::<EXPIRED_BLOOM_WORDS>::hashes(key);
            println!("pub fn test_ses_archive_pair_{i}_{exact}() -> bool:");
            println!(
                "\tlet h=ses_archive_key(ticket: {}, generation: {}, exact: {exact})",
                c.ticket, c.generation
            );
            println!("\treturn h.first=={a} and h.step=={b}");
        }
    }
    for (i, c) in keys().iter().enumerate() {
        println!("pub fn test_ses_archive_key_{i}() -> bool:");
        println!("\tvar bits: FixedArray[u32,6]=fixed_new()");
        println!("\tif not ses_archive_probes(session: {}, owner: {}, ticket: {}, generation: {}, kind: {}, edit dst: bits.as_mut_slice()): return false",
                 c.session,c.owner,c.ticket,c.generation,kind_tag(c.kind)-1);
        let cmp: Vec<_> = probes(c)
            .iter()
            .enumerate()
            .map(|(i, b)| format!("bits[{i}]=={b}"))
            .collect();
        println!("\treturn {}", cmp.join(" and "));
    }
}

fn traces() {
    type Case = (usize, u64, Vec<(u64, u64, usize)>, u32);
    let len = |t, g, n| {
        let e = make_entry(t, g, &"a".repeat(n));
        serde_json::to_vec(&(&e.capability, Some(e.why), 1u64))
            .unwrap()
            .len() as u64
            + 1
    };
    let half = len(7, 1, 250) + len(8, 1, 200) + 4;
    let tomb = serde_json::to_vec(&(
        make_entry(7, 1, "").capability,
        Option::<Requested>::None,
        1u64,
    ))
    .unwrap()
    .len() as u64
        + 1;
    let mut cases: Vec<Case> = vec![
        (1, 2000, vec![(7, 1, 500), (7, 2, 500), (8, 3, 1)], 2),
        (1, 2000, vec![(7, 1, 2), (7, 2, 1500), (9, 3, 5)], 0),
        (1, 4000, vec![(11, 1, 5), (12, 1, 6)], 3),
        (
            2,
            4000,
            vec![(7, 9, 10), (7, 1, 5), (7, 9, 4), (8, 1, 0), (7, 9, 0)],
            0,
        ),
        (0, 0, vec![(7, 1, 1), (8, 1, 2), (9, 3, 0)], 0),
        (1, 2000, vec![(7, 1, 500), (7, 2, 500), (8, 3, 1)], 1),
        (
            1,
            2000,
            vec![
                (7, 1, 500),
                (7, 2, 500),
                (8, 3, 1),
                (9, 1, 500),
                (8, 1, 1),
                (7, 9, 300),
            ],
            0,
        ),
    ];
    for pad in [250, half as usize + 200] {
        cases.push((
            1,
            half * 2,
            vec![(7, 1, 250), (8, 1, 200), (7, 1, pad), (9, 1, 5)],
            2,
        ));
    }
    for cap in [
        tomb * 2 - 1,
        tomb * 2,
        len(7, 1, 1) * 2 - 1,
        len(7, 1, 1) * 2,
        len(7, 1, 1) * 4,
    ] {
        cases.push((1, cap, vec![(7, 1, 1), (7, 2, 1), (8, 3, 1)], 0));
    }
    for (i, (ram, disk, inputs, fault)) in cases.into_iter().enumerate() {
        println!("pub fn test_ses_archive_trace_{i}() -> bool:");
        println!(
            "\tvar a: FixedArray[u64,16980]=fixed_new()\n\tvar f: FixedArray[u64,80]=fixed_new()"
        );
        println!("\tif not ses_archive_new(edit s: a.as_mut_slice(), ram: {ram}, disk: {disk}, session: 10, epoch: 5): return false");
        let mut store = AbandonedStore::new(ram, disk);
        let mut observed = vec![];
        for &(t, g, n) in &inputs {
            let e = make_entry(t, g, &"a".repeat(n));
            let old = store
                .ram_ring
                .front()
                .and_then(|&(x, y)| store.get_ram(x, y))
                .cloned();
            let prev = store.spill_seq;
            store.insert(e.clone());
            let seq = store.spill_seq;
            let (mut length, mut tomb) = (0, false);
            if seq != prev {
                let x = old.unwrap();
                let full = serde_json::to_vec(&(&x.capability, Some(&x.why), seq))
                    .unwrap()
                    .len()
                    + 1;
                tomb = full as u64 > store.disk_cap_bytes / 2;
                length = if tomb {
                    serde_json::to_vec(&(&x.capability, Option::<Requested>::None, seq))
                        .unwrap()
                        .len()
                        + 1
                } else {
                    full
                };
                observed.push((x.why, seq));
            }
            println!("\tif not ses_archive_trace_put(edit s: a.as_mut_slice(), edit files: f.as_mut_slice(), ticket: {t}, gen: {g}, owner: 7, length: {length}, seq: {seq}, tomb: {tomb}): return false");
            let bytes = store.segments[0].bytes + store.segments[1].bytes;
            println!("\tif ses_archive_ram_len(a.as_slice())!={} or ses_archive_disk_bytes(a.as_slice())!={bytes} or ses_archive_expired_count(a.as_slice())!={} or a[16906]!={} or a[16904]!={}: return false",
                store.ram_ring.len(),store.expired_count,store.active_segment,store.lost_count);
        }
        if fault != 0 {
            let file = store
                .spill
                .as_ref()
                .unwrap()
                .path
                .join(AbandonedStore::segment_name(((fault - 1) % 2) as usize));
            if fault <= 2 {
                fs::remove_file(file).unwrap()
            } else {
                fs::OpenOptions::new()
                    .append(true)
                    .open(file)
                    .unwrap()
                    .write_all(b"extra-tampered-bytes\n")
                    .unwrap()
            }
        }
        let mut queries = std::collections::BTreeSet::from([(123, None)]);
        for &(t, g, _) in &inputs {
            queries.insert((t, Some(g)));
            queries.insert((t, None));
            let evicted = store.is_evicted_holder(&make_entry(t, g, "").capability);
            println!("\tif ses_archive_check(s: a.as_slice(), session: 42, generation: {g}, owner: 7, kind: 0, ticket: {t}, include_ram: false)!={evicted}: return false");
            println!("\tif ses_archive_has_ram_ticket(s: a.as_slice(), ticket: {t})!={} or (ses_archive_get_ram(s: a.as_slice(), ticket: {t}, generation: {g})!=0)!={}: return false", store.has_ram_ticket(t), store.get_ram(t,g).is_some());
        }
        for (t, gen) in queries {
            let mut seq = 0;
            let (tag, uncertain) = match store.lookup_why(t, gen) {
                AbandonedLookup::Found(why) => {
                    if !store
                        .ram_ring
                        .iter()
                        .any(|&(x, y)| x == t && gen.is_none_or(|g| g == y))
                    {
                        seq = observed.iter().rev().find(|(w, _)| w == &*why).unwrap().1;
                    }
                    (0, false)
                }
                AbandonedLookup::Expired(e) => (1, e.uncertain),
                AbandonedLookup::SpillUnreadable => (2, false),
                AbandonedLookup::NotFound => (3, false),
            };
            let reference = gen.map_or(tag == 0 || (tag == 1 && !uncertain), |g| {
                store.has_reference(t, g)
            });
            println!("\tif not ses_archive_trace_find(edit s: a.as_mut_slice(), edit files: f.as_mut_slice(), ticket: {t}, gen: {}, exact: {}, fault: {fault}, tag: {tag}, uncertain: {uncertain}, reference: {reference}, seq: {seq}): return false",gen.unwrap_or(0),gen.is_some());
        }
        println!(
            "\treturn ses_archive_trace_close(edit s: a.as_mut_slice(), dir: {})",
            store.spill.is_some()
        );
    }
}

fn audit_boundaries() {
    println!("pub fn test_ses_archive_clamps() -> bool:");
    println!("\tvar s: FixedArray[u64,16990]=fixed_new()");
    for i in 0..=3 {
        let a = AbandonedStore::new(i, i as u64);
        println!("\tif not ses_archive_new(edit s: s.as_mut_slice(), ram: {i}, disk: {i}, session: 8, epoch: 5): return false");
        println!(
            "\tif s[SES_AR_CAP]!={} or s[SES_AR_DISK]!={}: return false",
            a.ram_cap, a.disk_cap_bytes
        );
    }
    println!("\treturn true");
    let mut a = AbandonedStore::new(usize::MAX, 4000);
    for i in 0..1025 {
        a.insert(make_entry(i / 2, 1024 - i, ""));
    }
    let mut digest = 0u64;
    for t in 0..=512 {
        let newest = a.ram_by_ticket[&t].newest;
        let entry = a.get_ram(t, newest).unwrap();
        assert_eq!(
            a.lookup_why(t, None),
            AbandonedLookup::Found(Box::new(entry.why.clone()))
        );
        digest = digest.wrapping_mul(65537).wrapping_add(newest);
    }
    println!("pub fn test_ses_archive_newest() -> bool:\n\treturn ses_archive_growth(expected: {digest}, compare: true)");
    println!("pub fn test_ses_archive_saturated() -> bool:");
    for (best, last) in [
        (u64::MAX - 1, u64::MAX),
        (u64::MAX, u64::MAX),
        (u64::MAX, u64::MAX - 1),
    ] {
        let mut a = AbandonedStore::new(1, 10000);
        a.spill_seq = best - 1;
        a.insert(make_entry(2, 1, ""));
        a.insert(make_entry(2, 2, ""));
        a.record_lost_entry(2, 1, last);
        let tag = match a.lookup_why(2, Some(1)) {
            AbandonedLookup::Found(_) => 0,
            AbandonedLookup::SpillUnreadable => 2,
            other => panic!("{other:?}"),
        };
        println!("\tif not ses_archive_lost_boundary(best: {best}, last: {last}, tag: {tag}): return false");
    }
    println!("\treturn true");
}
