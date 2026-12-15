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
    if std::env::args().nth(1).is_some() {
        return bench();
    }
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
