// Seeded and hand-built numbered stores, read by Rust and by K.

/// Seeded numbered stores: logs of strict and relaxed commits, runs of rows
/// and of deletes, manifests in both slots; then a record field rewritten and
/// resealed, a stale record left past the end, a manifest field changed, a
/// byte flipped, a file cut or dropped. Rust and K read each one (WORKAROUNDS
/// R11; AUDIT finding 8).
#[test]
fn generated_numbered_stores() {
    use crate::writer_tests::{self as w, Entry, Log};
    let count: u64 = std::env::var("GEN_NUMBERED").ok().and_then(|v| v.parse().ok()).unwrap_or(100000);
    let seed: u64 = std::env::var("GEN_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x5eed);
    let mut out = std::env::var("GEN_NUMBERED_OUT").ok().map(|p| std::fs::File::create(p).unwrap());
    let mut classes: BTreeMap<(u32, u64), u64> = BTreeMap::new();
    let (mut kept, mut stores) = (0u64, 0u64);
    let mut differences: Vec<String> = Vec::new();
    for i in 0..count {
        let mut r = GRng(seed ^ 0xA5A5_0000_0000 ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..4 { r.next(); }
        let epoch = 1 + r.below(9);
        let nruns = r.below(3) as usize;
        let mut runs: Vec<(u32, w::Run)> = Vec::new();
        let mut last = 0u64;
        for j in 0..nruns {
            last += 1 + r.below(5);
            let n = 1 + r.below(6);
            let mut keys: Vec<Vec<u8>> = (0..n).map(|_| vec![b'k', b'0' + r.below(9) as u8, b'a' + r.below(3) as u8]).collect();
            keys.sort();
            keys.dedup();
            let run = if r.chance(30) && j + 1 < nruns {
                let entries: Vec<Entry> = keys.iter().map(|k| (k.clone(), if r.chance(40) { None } else { Some(vec![j as u8; r.below(30) as usize]) })).collect();
                w::layer(&entries, last)
            } else {
                let rows: Vec<(Vec<u8>, Vec<u8>)> = keys.iter().map(|k| (k.clone(), vec![j as u8 + 1; r.below(30) as usize])).collect();
                w::run(&rows, last)
            };
            runs.push((3 + j as u32, run));
        }
        runs.reverse();
        let first = last + 1;
        let nlogs = 1 + r.below(2) as usize;
        let mut logs: Vec<Log> = Vec::new();
        let mut next = first;
        for l in 0..nlogs {
            let mut log = Log::new(epoch + l as u64 * r.below(2), next);
            for c in 0..r.below(5) {
                let batch: Vec<Entry> = (0..1 + r.below(3)).map(|x| (vec![b'k', b'0' + r.below(9) as u8, b'a' + x as u8], if r.chance(15) { None } else { Some(vec![c as u8; r.below(50) as usize]) })).collect();
                if r.chance(50) { log.strict(&batch); } else { log.relaxed(&batch); }
            }
            if l + 1 < nlogs || r.chance(30) { log.pad(); }
            next = log.next;
            logs.push(log);
        }
        let mut manifest = w::Manifest {
            generation: 2 + r.below(3),
            epoch,
            next: 9,
            runs: runs.iter().map(|(n, run)| run.named(*n)).collect(),
            logs: (0..nlogs as u32).map(|l| 5 + l).collect(),
            first,
        };
        let edit = r.below(14);
        let mut files = w::Files::new();
        // A record field rewritten under its own checksum, in a record within one unit.
        if edit == 0 || edit == 1 {
            let log = &mut logs[r.below(nlogs as u64) as usize];
            let whole: Vec<_> = log.records.iter().filter(|x| x.start / UNIT == (x.end - 1) / UNIT).cloned().collect();
            if !whole.is_empty() {
                let range = whole[r.below(whole.len() as u64) as usize].clone();
                let field = r.pick(&[4usize, 8, 16, 24, 8, 16]);
                let width = if field == 4 || field == 24 { 4 } else { 8 };
                let at = range.start + field;
                let old = u64::from_le_bytes({ let mut b = [0; 8]; b[..width].copy_from_slice(&log.bytes[at..at + width]); b });
                let v = match r.below(6) { 0 => old.wrapping_add(1), 1 => old.wrapping_sub(1), 2 => 0, 3 => old ^ 1, 4 => u64::MAX, _ => old.wrapping_add(2) };
                log.bytes[at..at + width].copy_from_slice(&v.to_le_bytes()[..width]);
                w::reseal(&mut log.bytes, range.start..range.end - 4, range.end - 4);
            }
        }
        // A stale record a unit or more past the end, the witness a lost flush leaves.
        if edit == 2 || edit == 3 {
            let log = &mut logs[nlogs - 1];
            let at = log.bytes.len().next_multiple_of(UNIT) + UNIT * r.below(3) as usize;
            let num = log.next.wrapping_add(r.below(3)).wrapping_sub(1);
            let flushed = match r.below(6) { 0 => num, 1 => num.wrapping_sub(1), 2 => num + 1, 3 => log.next.wrapping_sub(1), 4 => log.next, _ => 0 };
            let body = w::entries(&[(b"zz".to_vec(), Some(b"stale".to_vec()))]);
            w::put_record(&mut log.bytes, at, UNIT, (num, flushed, r.next() as u32), &body);
            if r.chance(50) { let n = log.bytes.len().next_multiple_of(UNIT); log.bytes.resize(n, 0); }
        }
        if edit == 4 {
            match r.below(6) {
                0 => manifest.first = manifest.first.wrapping_add(r.pick(&[1, u64::MAX])),
                1 => manifest.next = r.pick(&[0, 3, 5, 6, u32::MAX]),
                2 => manifest.epoch = r.pick(&[0, u64::MAX, epoch + 1]),
                3 => if let Some(run) = manifest.runs.first_mut() { run.1 += r.pick(&[1, u64::MAX]); },
                4 => if let Some(run) = manifest.runs.first_mut() { run.2 ^= 1; },
                _ => manifest.logs.reverse(),
            }
        }
        if edit == 5 && !runs.is_empty() {
            let k = r.below(runs.len() as u64) as usize;
            let run = runs[k].1.clone();
            let block = r.below(run.filters.len() as u64) as usize;
            runs[k].1 = run.filtered(block, [r.next() as u8; 16]);
            manifest.runs[k] = runs[k].1.named(runs[k].0);
        }
        let other = w::Manifest { generation: r.pick(&[1, 1, manifest.generation, manifest.generation + 1]), epoch: 0, next: 3, runs: vec![], logs: vec![], first: 1 };
        let (a, b) = if r.chance(50) { (manifest.slot(), other.slot()) } else { (other.slot(), manifest.slot()) };
        files.insert(0, a);
        if r.chance(85) { files.insert(1, b); }
        for (n, run) in &runs { files.insert(*n, run.bytes.clone()); }
        for (l, log) in logs.iter().enumerate() { files.insert(5 + l as u32, log.bytes.clone()); }
        let ids: Vec<u32> = files.keys().copied().collect();
        let id = ids[r.below(ids.len() as u64) as usize];
        if edit == 6 || edit == 7 {
            let b = files.get_mut(&id).unwrap();
            if !b.is_empty() { let at = r.below(b.len() as u64) as usize; b[at] ^= 1 << r.below(8); }
        } else if edit == 8 {
            let b = files.get_mut(&id).unwrap();
            let n = r.below(b.len() as u64 + 1) as usize;
            b.truncate(n);
        } else if edit == 9 {
            files.remove(&id);
        } else if edit == 10 {
            files.insert(40 + r.below(3) as u32, vec![r.next() as u8; r.below(64) as usize]);
        }
        let rust = crate::read(&files);
        let k = g_k(|| crate::adapter::read(&files));
        match k {
            Ok(k) if k == rust => {
                if matches!(rust, Outcome::Store(_)) { stores += 1; }
                let (code, _) = crate::kcheck::expected(&rust);
                let seen = classes.entry((code, edit)).or_default();
                *seen += 1;
                let size: usize = files.values().map(Vec::len).sum();
                if let Some(out) = out.as_mut() {
                    if *seen <= 3 && size < 48_000 && kept < 600 {
                        use std::io::Write;
                        let (input, dir) = crate::kcheck::packed(&files);
                        let (code, bytes) = crate::kcheck::expected(&rust);
                        for word in [dir.len() as u32, input.len() as u32, code, bytes.len() as u32].into_iter().chain(dir) {
                            out.write_all(&word.to_le_bytes()).unwrap();
                        }
                        out.write_all(&input).unwrap();
                        out.write_all(&bytes).unwrap();
                        kept += 1;
                    }
                }
            }
            k => {
                let text = format!("numbered store {i} (seed {seed}, edit {edit}): Rust {} K {}", g_outcome(&rust), k.map(|o| g_outcome(&o)).unwrap_or_else(|e| format!("panic {e}")));
                if differences.len() < 30 { std::println!("{text}"); }
                differences.push(text);
            }
        }
    }
    let reached: std::collections::BTreeSet<_> = classes.keys().map(|c| c.0).collect();
    std::println!("numbered outcome classes reached: {reached:?}");
    std::println!("{kept} generated numbered cases written");
    assert!(differences.is_empty(), "{} differences; first: {}", differences.len(), differences[0]);
    std::println!("{count} generated numbered stores matched ({stores} stores)");
}

/// Writes a numbered case in the form oracle/collect.py reads.
fn g_numbered(out: &mut std::fs::File, files: &crate::writer_tests::Files, rust: &Outcome) {
    use std::io::Write;
    let (input, dir) = crate::kcheck::packed(files);
    let (code, bytes) = crate::kcheck::expected(rust);
    for word in [dir.len() as u32, input.len() as u32, code, bytes.len() as u32].into_iter().chain(dir) {
        out.write_all(&word.to_le_bytes()).unwrap();
    }
    out.write_all(&input).unwrap();
    out.write_all(&bytes).unwrap();
}

/// A log of `batches`, then one record whose body is `body` as given.
fn g_raw_log(epoch: u64, first: u64, batches: &[Vec<crate::writer_tests::Entry>], body: &[u8]) -> Vec<u8> {
    let mut log = crate::writer_tests::Log::new(epoch, first);
    for b in batches { log.strict(b); }
    log.pad();
    let at = log.bytes.len();
    crate::writer_tests::put_record(&mut log.bytes, at, log.unit, (log.next, log.flushed, log.before), body);
    log.bytes
}

/// A store of one manifest naming logs 5.. (and runs given as (number, run)).
fn g_store(epoch: u64, first: u64, runs: &[(u32, crate::writer_tests::Run)], logs: Vec<Vec<u8>>) -> crate::writer_tests::Files {
    use crate::writer_tests as w;
    let manifest = w::Manifest {
        generation: 2, epoch, next: 9,
        runs: runs.iter().map(|(n, r)| r.named(*n)).collect(),
        logs: (0..logs.len() as u32).map(|l| 5 + l).collect(), first,
    };
    let other = w::Manifest { generation: 1, epoch: 0, next: 3, runs: vec![], logs: vec![], first: 1 };
    let mut files = w::Files::new();
    files.insert(0, manifest.slot());
    files.insert(1, other.slot());
    for (n, r) in runs { files.insert(*n, r.bytes.clone()); }
    for (l, b) in logs.into_iter().enumerate() { files.insert(5 + l as u32, b); }
    files
}

/// Hand-built numbered stores for the boundaries kmutate found no committed
/// vector for (mutation-survivors.tsv lists the equivalent ones). Each names
/// the K line it holds and the answer Rust must give, so a change in the
/// writer helpers cannot quietly move a case off its branch.
#[test]
fn generated_mutation_cases() {
    let kv = |k: &str, v: &str| (k.as_bytes().to_vec(), Some(v.as_bytes().to_vec()));
    let mut cases: Vec<(&str, &str, crate::writer_tests::Files)> = Vec::new();
    // core.lsrk:94: an entry list ending 1 to 5 bytes short of a header.
    for tail in 1..=5usize {
        let mut body = crate::writer_tests::entries(&[kv("ka", "v")]);
        body.extend(&[1u8, 0, 0, 0, 0][..tail]);
        cases.push(("core.lsrk:94 short entry header", "CannotRecover(Entries)", g_store(3, 1, &[], vec![g_raw_log(3, 1, &[vec![kv("k0", "a")]], &body)])));
    }
    // run.lsrk kmutate (round 2): an empty run, which the footer's index bound
    // (index<=size-56) must let through; the same run stating two levels, whose
    // second level then has no page (sr_index begin==top); a block of exactly
    // 4,096 bytes holding two entries; a leaf index page of exactly 4,096 bytes;
    // an index offset 2^32 past its block; and a block shorter than any entry.
    {
        use crate::writer_tests as w;
        let log = || { let mut l = w::Log::new(3, 2); l.strict(&[kv("ka", "v")]); l.bytes.clone() };
        let empty = w::run(&[], 1);
        cases.push(("run.lsrk:120 an empty run", "Store(1 rows", g_store(3, 2, &[(3, empty.clone())], vec![log()])));
        let mut deep = empty.clone();
        let footer = deep.bytes.len() - 40;
        deep.bytes[footer + 6..footer + 8].copy_from_slice(&2u16.to_le_bytes());
        w::reseal(&mut deep.bytes, footer..footer + 36, footer + 36);
        cases.push(("run.lsrk:8 an empty run stating two levels", "CannotRecover(RunIndex)", g_store(3, 2, &[(3, deep)], vec![log()])));
        let full = w::run(&[(b"a".to_vec(), vec![1u8; 2040]), (b"b".to_vec(), vec![2u8; 2038])], 1);
        assert_eq!(full.blocks.len(), 1);
        assert_eq!(full.blocks[0].len(), 4096);
        cases.push(("run.lsrk:83 a block of exactly 4096 bytes", "Store(3 rows", g_store(3, 2, &[(3, full)], vec![log()])));
        let blocks: Vec<Vec<w::Entry>> = (0u8..140).map(|k| vec![(vec![k], Some(vec![k]))]).collect();
        let wide = w::run_of(&blocks, w::shape(140, 1), 1);
        assert_eq!(wide.depth, 2);
        assert_eq!(wide.pages[0].0.len(), 4096);
        cases.push(("run.lsrk:44 a leaf index page of exactly 4096 bytes", "Store(141 rows", g_store(3, 2, &[(3, wide)], vec![log()])));
        let mut far = w::run(&[(b"a".to_vec(), vec![1u8; 9]), (b"b".to_vec(), vec![2u8; 9])], 1);
        let at = far.index.start + 2;
        let off = u64::from_le_bytes(far.bytes[at..at + 8].try_into().unwrap()) + (1u64 << 32);
        far.bytes[at..at + 8].copy_from_slice(&off.to_le_bytes());
        let far = far.resealed();
        cases.push(("run.lsrk:44 an index offset 2^32 past its block", "CannotRecover(RunIndex)", g_store(3, 2, &[(3, far)], vec![log()])));
        // Two blocks; the second is cut to six bytes and its checksum, and the
        // leaf entry naming it states that size.
        let two = w::run_of(&[vec![(b"a".to_vec(), Some(vec![1u8; 9]))], vec![(b"b".to_vec(), Some(vec![2u8; 9]))]], w::shape(2, 1), 1);
        let cut = two.blocks[1].start + 6;
        let mut bytes = two.bytes[..cut].to_vec();
        let sum = w::crc(&bytes[two.blocks[1].start..cut]);
        bytes.extend(sum.to_le_bytes());
        let shift = two.blocks[1].len() - 10;
        let mut leaf = two.bytes[two.index.start..two.index.end].to_vec();
        let entry = leaf.len() - 4 - (30 + 1);
        leaf[entry + 10..entry + 14].copy_from_slice(&10u32.to_le_bytes());
        let body = leaf.len() - 4;
        let page_sum = w::crc(&leaf[..body]);
        leaf[body..].copy_from_slice(&page_sum.to_le_bytes());
        bytes.extend(&leaf);
        let mut footer = two.bytes[two.index.end..].to_vec();
        footer[8..12].copy_from_slice(&page_sum.to_le_bytes());
        let footer_sum = w::crc(&footer[..36]);
        footer[36..].copy_from_slice(&footer_sum.to_le_bytes());
        bytes.extend(&footer);
        assert_eq!(bytes.len(), two.bytes.len() - shift);
        let short = w::Run { bytes, ..two.clone() };
        cases.push(("run.lsrk:44 a block shorter than any entry", "CannotRecover(RunIndex)", g_store(3, 2, &[(3, short)], vec![log()])));
    }
    // Budget stores (oracle/budget.lsrk): K reads each with every arena budget
    // from its size up and must answer 21 or Rust's answer, so a capacity
    // branch that is ignored (log.lsrk:95, :116) shows as a third answer.
    // The first store's witness is also the main scan's first boundary, whose
    // probe needs the same bytes first; the second's is not.
    let mut budget: Vec<(&str, &str, crate::writer_tests::Files)> = Vec::new();
    {
        use crate::writer_tests as w;
        let mut log = w::Log::new(3, 1);
        log.strict(&[kv("ka", "v1")]);
        log.relaxed(&[kv("kb", "v2")]);
        log.pad();
        let plain = log.bytes.clone();
        let mut lost = log.bytes.clone();
        let body = w::entries(&[(b"zz".to_vec(), Some(vec![0u8; 3000]))]);
        w::put_record(&mut lost, 3 * UNIT, UNIT, (5, 3, 0x1234), &body);
        lost.resize(4 * UNIT, 0);
        budget.push(("records then a lost flush witness three units on", "CannotRecover(LostFlushed)", g_store(3, 1, &[], vec![lost])));
        // The main scan probes only the first boundary, which here holds
        // nothing, so the witness scan's probe of unit 4 is the first to need
        // the record's 3,040 bytes (log.lsrk:116 holds that failure).
        let mut later_lost = log.bytes.clone();
        w::put_record(&mut later_lost, 4 * UNIT, UNIT, (5, 3, 0x1234), &body);
        later_lost.resize(5 * UNIT, 0);
        budget.push(("records, an empty unit, then a lost flush witness", "CannotRecover(LostFlushed)", g_store(3, 1, &[], vec![later_lost])));
        budget.push(("two records", "Store", g_store(3, 1, &[], vec![plain.clone()])));
        // Four relaxed records in one unit under a boundary that claims a
        // 4,000-byte record and fails its checksum: every record's scan probes
        // that claim, and each failed probe must release its copy
        // (log.lsrk:32), or the read needs some 16 KB more than the sweep's span.
        let mut claimed = w::Log::new(3, 1);
        for k in 0..4u8 {
            claimed.relaxed(&[(vec![b'k', b'a' + k], Some(vec![b'v'; 8]))]);
        }
        let mut claimed = claimed.bytes.clone();
        assert!(claimed.len() < UNIT + 400);
        claimed.resize(2 * UNIT, 0);
        claimed.extend(4000u32.to_le_bytes());
        claimed.extend((!4000u32).to_le_bytes());
        claimed.resize(3 * UNIT, 0);
        budget.push(("four records under a failed boundary claim", "Store", g_store(3, 1, &[], vec![claimed])));
        let run = w::run(&[(b"ra".to_vec(), vec![7u8; 40]), (b"rb".to_vec(), vec![8u8; 9])], 1);
        let mut later = w::Log::new(3, 2);
        later.strict(&[kv("ka", "v3")]);
        budget.push(("a run and a log", "Store", g_store(3, 2, &[(3, run)], vec![later.bytes.clone()])));
    }
    if let Ok(path) = std::env::var("GEN_BUDGET_OUT") {
        let mut k = String::from("// Generated by oracle/generated/numbered.rs (generated_mutation_cases); commit_vectors.sh copies it.\n");
        for (i, (name, want, files)) in budget.iter().enumerate() {
            let rust = crate::read(files);
            assert!(g_outcome(&rust).starts_with(want), "{name}: Rust {}", g_outcome(&rust));
            let (input, dir) = crate::kcheck::packed(files);
            let (code, _) = crate::kcheck::expected(&rust);
            let size = input.len().next_power_of_two();
            k += &format!("\n// {name}: Rust {}\nfn sr_budget_case_{i}(edit input: Slice[u8], edit dir: Slice[u32]) -> bool:\n\tfacets no_gc, fuel\n\tfor i in 0..<input.len:\n\t\tinput[i]=0\n", g_outcome(&rust));
            let mut at = 0;
            while at < input.len() {
                if input[at] == 0 { at += 1; continue; }
                let mut end = at;
                let mut zeros = 0;
                while end < input.len() && zeros < 8 { if input[end] == 0 { zeros += 1 } else { zeros = 0 } end += 1; }
                let end = end - zeros;
                let lit: String = input[at..end].iter().map(|b| format!("\\x{b:02x}")).collect();
                k += &format!("\tif not sr_budget_put(edit input: input, at: {at}, bytes: b\"{lit}\"): return false\n");
                at = end;
            }
            for (j, v) in dir.iter().enumerate() { k += &format!("\tdir[{j}]={v}\n"); }
            k += "\treturn true\n";
            k += &format!("\npub fn test_sr_budget_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar input: FixedArray[u8, {size}]=fixed_new()\n\tvar dir: FixedArray[u32, {}]=fixed_new()\n\tvar dst: FixedArray[u8, 4096]=fixed_new()\n\tif not sr_budget_case_{i}(edit input: input.as_mut_slice(), edit dir: dir.as_mut_slice()): return false\n\treturn sr_budget_sweep(input: input.as_slice().take({}), directory: dir.as_slice(), want: {code}, span: 8192, edit dst: dst.as_mut_slice())\n", dir.len(), input.len());
        }
        std::fs::write(path, k).unwrap();
    }
    let mut out = std::env::var("GEN_CASES_OUT").ok().map(|p| std::fs::File::create(p).unwrap());
    let mut failures = Vec::new();
    for (line, want, files) in &cases {
        let rust = crate::read(files);
        let k = g_k(|| crate::adapter::read(files));
        let got = g_outcome(&rust);
        if !got.starts_with(want) { failures.push(format!("{line}: Rust {got}, case expects {want}")); }
        match k {
            Ok(k) if k == rust => {}
            k => failures.push(format!("{line}: Rust {got}, K {}", k.map(|o| g_outcome(&o)).unwrap_or_else(|e| format!("panic {e}")))),
        }
        if let Some(out) = out.as_mut() { g_numbered(out, files, &rust); }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    std::println!("{} mutation cases matched", cases.len());
}
