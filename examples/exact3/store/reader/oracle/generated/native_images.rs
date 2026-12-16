// The native image tests: seeded images, the audit's fixed images and the
// claimed log, each read by Rust and by K and compared whole.

/// Writes a case in the form oracle/images.py reads.
fn g_emit(out: &mut std::fs::File, mode: u32, image: &Image, outcome: &Outcome) {
    g_emit_with(out, mode, &selector(), image, outcome);
}

/// The same, read under the selector `s`.
fn g_emit_with(out: &mut std::fs::File, mode: u32, s: &[u8], image: &Image, outcome: &Outcome) {
    use std::io::Write;
    let (status, bytes) = crate::kcheck::expected(outcome);
    writeln!(out, "{mode} {status} 0 {} 0 {}", bytes.len(), image.len()).unwrap();
    out.write_all(&s).unwrap();
    out.write_all(&bytes).unwrap();
    for (k, v) in image {
        writeln!(out, "{} {}", k.len(), v.len()).unwrap();
        out.write_all(k.as_bytes()).unwrap();
        out.write_all(v).unwrap();
    }
}

/// AUDIT finding 1, built as the auditor built it: one root at generation 2;
/// a head of generation 4 naming root 1 with durable generation 2; a head of
/// generation 2 naming root 3, above every root, with its live end at 4096;
/// a log of two commits. Rust reads the newest root whole.
fn g_audit_images() -> Vec<Image> {
    let mut images = Vec::new();
    for (flags_new, flags_old, commits, end_old) in [(2u32, 2u32, 2usize, 4096u64), (0, 0, 2, 4096), (2, 0, 3, 4096), (0, 2, 2, 8192), (2, 2, 4, 0)] {
        let mut r = GRng(0x1d2e3f ^ u64::from(flags_new) << 8 ^ commits as u64);
        let (store, _) = g_log_store_of(&mut r, Some(commits));
        let log_len = store.files["l2"].len() as u64;
        let mut root = store.root.clone();
        root.generation = 2;
        let mut newest = store.root.clone();
        newest.kind = HEAD;
        newest.generation = 4;
        newest.root = 1;
        newest.durable = 2;
        newest.ends = [0, log_len];
        newest.flags = flags_new;
        let mut prior = newest.clone();
        prior.generation = 2;
        prior.root = 3;
        prior.durable = 0;
        prior.ends = [0, end_old];
        prior.flags = flags_old;
        let mut slots = root.render();
        slots.resize(3 * UNIT, 0);
        slots.extend(newest.render());
        slots.extend(prior.render());
        slots.resize(SLOTS * UNIT, 0);
        let mut image = store.files.clone();
        image.insert("0".into(), slots);
        images.push(image);
    }
    images
}

/// Commit counters at the top of their range (AUDIT, native.lsrk:79): a frozen
/// segment whose log ends at commit u64::MAX, then a live one that begins at
/// u64::MAX, which Rust refuses as out of sequence; and the same a step lower.
fn g_counter_images() -> Vec<Image> {
    let mut images = Vec::new();
    for (root_commit, frozen_first, commits, live_first) in [
        (u64::MAX - 2, u64::MAX - 1, 2usize, u64::MAX),
        (u64::MAX - 3, u64::MAX - 2, 2, u64::MAX),
        (u64::MAX - 1, u64::MAX, 0, u64::MAX),
        (u64::MAX - 2, u64::MAX - 1, 1, u64::MAX),
    ] {
        let ids6 = ids(6);
        let mut log = first_unit(&ids6);
        let mut r = GRng(0x77 ^ root_commit);
        let place = g_segment(&mut log, &ids6, 0xA, UNIT, 2, 1, frozen_first);
        let mut view = crate::writer_tests::Log::new(1, frozen_first);
        let mut ends = Vec::new();
        let place = g_commits(&mut r, &mut log, &ids6, place, &mut view, commits, &mut ends);
        let at = place.next_multiple_of(UNIT);
        g_segment(&mut log, &ids6, 0xA, at, 3, 1, live_first);
        let mut layout = vec![0u8; 96];
        layout.extend(0u32.to_le_bytes());
        let root = GSlot {
            kind: ROOT, store: STORE, generation: 1, epoch: 1, next: 4, flags: 0,
            segs: [GSeg { log: 2, file: 2, id: 6, frame: UNIT as u64, first: frozen_first, epoch: 1 },
                   GSeg { log: 3, file: 2, id: 6, frame: at as u64, first: live_first, epoch: 1 }],
            frozen_end: 0, commit: root_commit, root: 0, ends: [0, 0], durable: 0, layout,
        };
        let mut slots = root.render();
        slots.resize(SLOTS * UNIT, 0);
        images.push(Image::from([("0".into(), slots), ("l2".into(), log)]));
    }
    images
}

/// Slots naming 135, 136 and 137 run files in a root and in a head: a slot
/// holds at most SLOT_FILES (136), which fills a head to its checksum
/// (kmutate, heads.lsrk:24).
fn g_mutation_images() -> Vec<Image> {
    let mut images = Vec::new();
    for (in_head, count) in [(false, 135u32), (false, 136), (false, 137), (true, 135), (true, 136), (true, 137)] {
        let mut layout = vec![0u8; 96];
        layout.extend(count.to_le_bytes());
        for i in 0..count {
            layout.extend((100 + i).to_le_bytes());
            layout.extend(u64::from(i + 1).to_le_bytes());
            layout.extend(4096u64.to_le_bytes());
            layout.extend(u64::from(i).to_le_bytes());
        }
        let mut r = GRng(0x136 ^ u64::from(count) ^ u64::from(in_head) << 12);
        let (store, _) = g_log_store_of(&mut r, Some(2));
        let log_len = store.files["l2"].len() as u64;
        let mut root = store.root.clone();
        let mut slots;
        if in_head {
            let mut head = store.root.clone();
            head.kind = HEAD;
            head.generation = root.generation + 1;
            head.root = 1;
            head.durable = 0;
            head.ends = [0, log_len];
            head.flags = 0;
            head.layout = layout;
            slots = root.render();
            slots.resize(3 * UNIT, 0);
            slots.extend(head.render());
        } else {
            root.layout = layout;
            slots = root.render();
        }
        slots.resize(SLOTS * UNIT, 0);
        let mut image = store.files.clone();
        image.insert("0".into(), slots);
        images.push(image);
    }
    images
}

#[test]
fn generated_native_images() {
    let count: u64 = std::env::var("GEN_IMAGES").ok().and_then(|v| v.parse().ok()).unwrap_or(20000);
    let seed: u64 = std::env::var("GEN_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x5eed);
    let mut out = std::env::var("GEN_OUT").ok().map(|p| std::fs::File::create(p).unwrap());
    let s = selector();
    let mut classes: BTreeMap<(u32, String, u64), u64> = BTreeMap::new();
    let mut kept = 0u64;
    let mut interesting_kept = 0u64;
    let mut above_kept = 0u64;
    let mut shapes: BTreeMap<(u64, bool, u32), u64> = BTreeMap::new();
    let mut differences: Vec<String> = Vec::new();
    let mut calls = 0u64;
    let mut stores = 0u64;
    for (j, image) in g_audit_images().iter().chain(&g_counter_images()).chain(&g_mutation_images()).chain(&g_frame_images()).chain(&g_part_edit_images()).chain(&g_slot_edit_images()).enumerate() {
        for mode in [0u32, 1] {
            let rust = if mode == 0 { read_native(7, &s, image) } else { read_native_synced(7, &s, image) };
            let k = g_k(|| crate::adapter::native(7, &s, image, mode));
            assert_eq!(k.as_ref().ok(), Some(&rust), "audit image {j} mode {mode}: Rust {}", g_outcome(&rust));
            if let Some(out) = out.as_mut() {
                g_emit(out, mode, image, &rust);
                kept += 1;
            }
        }
        std::println!("fixed image {j}: plain {}, synced {}", g_outcome(&read_native(7, &s, image)), g_outcome(&read_native_synced(7, &s, image)));
    }
    // The first frame image read under selectors with one field wrong.
    let base = &g_frame_images()[0];
    for (j, sv) in g_bad_selectors().iter().enumerate() {
        for mode in [0u32, 1] {
            let rust = if mode == 0 { read_native(7, sv, base) } else { read_native_synced(7, sv, base) };
            let k = g_k(|| crate::adapter::native(7, sv, base, mode));
            assert_eq!(k.as_ref().ok(), Some(&rust), "selector {j} mode {mode}: Rust {}", g_outcome(&rust));
            if let Some(out) = out.as_mut() {
                g_emit_with(out, mode, sv, base, &rust);
                kept += 1;
            }
        }
        std::println!("selector {j}: {}", g_outcome(&read_native(7, sv, base)));
    }
    // The random images keep up to 1,570 cases of their own, past the fixed ones.
    let fixed_kept = kept;
    for i in 0..count {
        let mut r = GRng(seed ^ (i.wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1);
        for _ in 0..4 { r.next(); }
        let parts = r.chance(55);
        let edit = if parts && r.chance(60) { Some(r.below(G_PART_EDITS)) } else { None };
        let (store, ends) = if parts {
            let st = g_parts_store(&mut r, edit);
            (st, vec![UNIT])
        } else {
            g_log_store(&mut r)
        };
        let slots = g_slots(&mut r, &store, &ends);
        // What the image is made of, so that each kind is kept for the K replay.
        let segs = store.root.segs;
        let mut shape = u64::from(parts) | u64::from(segs[0].log != 0) << 1 | u64::from(segs[0].log != 0 && segs[0].file != segs[1].file) << 2
            | u64::from(segs[0].log != 0 && segs[0].log >= segs[1].log) << 3;
        if g_above(&slots) { shape |= 1 << 5; }
        let mut image: Image = store.files.clone();
        image.insert("0".into(), slots);
        // A byte flipped with no reseal, a file cut or dropped.
        let damage = r.below(100);
        let names: Vec<String> = image.keys().cloned().collect();
        let name = names[r.below(names.len() as u64) as usize].clone();
        let mut flipped = None;
        if damage < 12 {
            let b = image.get_mut(&name).unwrap();
            if !b.is_empty() {
                let at = r.below(b.len() as u64) as usize;
                b[at] ^= 1 << r.below(8);
                flipped = Some(at);
            }
        } else if damage < 16 {
            let b = image.get_mut(&name).unwrap();
            let n = r.below(b.len() as u64 + 1) as usize;
            b.truncate(n);
        } else if damage < 18 && name != "0" {
            image.remove(&name);
        }
        let mut compare = |what: &str, mode: u32, rust: Outcome, k: Result<Outcome, String>, image: &Image, interesting: u8| {
            calls += 1;
            match k {
                Ok(k) if k == rust => {
                    if matches!(rust, Outcome::Store(_)) { stores += 1; }
                    let class = (mode, format!("{:?}", crate::kcheck::expected(&rust).0), (edit.unwrap_or(99) * 100 + u64::from(flipped.is_some())) * 64 + shape);
                    let seen = classes.entry(class).or_default();
                    *seen += 1;
                    let small = image.values().map(Vec::len).sum::<usize>() < 100_000;
                    if let Some(out) = out.as_mut() {
                        // Each class twice, then the synced answers the heads decided, with
                        // a budget of their own for a head above every root (finding 1).
                        let wanted = *seen <= 2 || (interesting == 1 && interesting_kept < 100) || (interesting == 2 && above_kept < 150);
                        if wanted && small && mode <= 1 && kept - fixed_kept < 1570 {
                            g_emit(out, mode, image, &rust);
                            kept += 1;
                            if *seen > 2 && interesting == 1 { interesting_kept += 1; }
                            if *seen > 2 && interesting == 2 { above_kept += 1; }
                        }
                    }
                }
                k => {
                    let text = format!("image {i} (seed {seed}, edit {edit:?}, flip {flipped:?}) {what}: Rust {} K {}",
                        g_outcome(&rust), k.map(|o| g_outcome(&o)).unwrap_or_else(|e| format!("panic {e}")));
                    if differences.len() < 30 { std::println!("{text}"); }
                    differences.push(text);
                }
            }
        };
        let plain = read_native(7, &s, &image);
        *shapes.entry((shape & 15, edit.is_some() || flipped.is_some() || damage < 18, crate::kcheck::expected(&plain).0)).or_default() += 1;
        let k = g_k(|| crate::adapter::native(7, &s, &image, 0));
        compare("read_native", 0, plain.clone(), k, &image, 0);
        // Where the synced reader answers otherwise than the plain one, the heads decided.
        let rust = read_native_synced(7, &s, &image);
        // The durable head decided when the newest head's own read was refused as missing.
        let durable = under_head(7, &s, &image, &image, false) == Outcome::CannotRecover(Rule::Missing);
        let above = durable && image.get("0").is_some_and(|b| g_above(b));
        let interesting = if above { 2 } else { u8::from(rust != plain) };
        let k = g_k(|| crate::adapter::native(7, &s, &image, 1));
        compare("read_native_synced", 1, rust, k, &image, interesting);
        // A writer that moves: the reads return this image and edits of it in turn.
        let mut script: Vec<Image> = vec![image.clone()];
        for _ in 0..r.below(3) {
            let mut other = image.clone();
            if let Some(slots) = other.get_mut("0") {
                if slots.len() == SLOTS * UNIT {
                    let u = 3 + r.below(4) as usize;
                    let v = 3 + r.below(4) as usize;
                    let (a, b) = (slots[u * UNIT..(u + 1) * UNIT].to_vec(), slots[v * UNIT..(v + 1) * UNIT].to_vec());
                    slots[u * UNIT..(u + 1) * UNIT].copy_from_slice(&b);
                    slots[v * UNIT..(v + 1) * UNIT].copy_from_slice(&a);
                    if r.chance(50) { slots[u * UNIT..(u + 1) * UNIT].fill(0); }
                }
            }
            if r.chance(30) { other.remove("l2"); }
            script.push(other);
        }
        let attempts = r.pick(&[0usize, 1, 2, 3, 8]);
        let (mut a, mut b) = (0usize, 0usize);
        let rust = read_native_moving(7, &s, attempts, || { a += 1; script[(a - 1) % script.len()].clone() });
        let k = g_k(|| crate::adapter::moving(7, &s, attempts, || { b += 1; script[(b - 1) % script.len()].clone() }));
        let reads_differ = a != b;
        compare("read_native_moving", 3, rust, k, &image, 0);
        if reads_differ {
            differences.push(format!("image {i}: moving reads Rust {a} K {b}"));
        }
        if let Some(slots) = image.get("0") {
            calls += 1;
            let rust = native_head(&s, slots);
            match g_k(|| crate::adapter::head(&s, slots)) {
                Ok(k) if k == rust => {}
                k => differences.push(format!("image {i}: native_head Rust {rust:?} K {k:?}")),
            }
        }
        for (name, file) in [("l2", 6u64), ("l3", 7)] {
            let Some(log) = image.get(name) else { continue };
            let n = log.len() as u64;
            for from in [UNIT as u64, r.pick(&ends) as u64, n, n + 1 + r.below(1 << 33), r.below(n + 1)] {
                calls += 1;
                let rust = native_log_end(STORE, file, from as usize, log);
                match g_k(|| crate::adapter::end(STORE, file, from as usize, log)) {
                    Ok(k) if k == rust => {}
                    k => differences.push(format!("image {i}: native_log_end({from}) Rust {rust:?} K {k:?}")),
                }
            }
        }
    }
    let reached: std::collections::BTreeSet<_> = classes.keys().map(|c| c.1.clone()).collect();
    std::println!("outcome classes reached: {reached:?}");
    std::println!("read_native outcomes by (shape, edited, code): {shapes:?}");
    // A log file of exactly EXTENT bytes (12 MiB), which Rust reads, and one
    // byte more, which it refuses. Kept last, past the cases images.py
    // writes as K literals.
    for extra in [0usize, 1] {
        let mut image = g_frame_images()[0].clone();
        image.get_mut("l2").unwrap().resize(EXTENT + extra, 0);
        for mode in [0u32, 1] {
            let rust = if mode == 0 { read_native(7, &s, &image) } else { read_native_synced(7, &s, &image) };
            let k = g_k(|| crate::adapter::native(7, &s, &image, mode));
            assert_eq!(k.as_ref().ok(), Some(&rust), "extent image {extra} mode {mode}: Rust {}", g_outcome(&rust));
            if let Some(out) = out.as_mut() {
                g_emit(out, mode, &image, &rust);
                kept += 1;
            }
        }
        std::println!("log of EXTENT+{extra} bytes: {}", g_outcome(&read_native(7, &s, &image)));
    }
    std::println!("{kept} generated cases written ({above_kept} with a head above every root)");
    assert!(differences.is_empty(), "{} differences; first: {}", differences.len(), differences[0]);
    std::println!("{count} generated native images matched ({calls} calls, {stores} stores)");
}

/// One log of `units` units whose every boundary claims a record that runs to
/// the end of the file (AUDIT finding 2): Rust answers at once, and K must too,
/// in memory linear in the log.
#[test]
fn generated_claimed_log() {
    let units: usize = std::env::var("GEN_UNITS").ok().and_then(|v| v.parse().ok()).unwrap_or(1100);
    let mut files = crate::writer_tests::Files::new();
    let reservation = crate::writer_tests::Manifest { generation: 1, epoch: 0, next: 3, runs: vec![], logs: vec![], first: 1 };
    let manifest = crate::writer_tests::Manifest { generation: 2, epoch: 7, logs: vec![2], ..reservation.clone() };
    let mut log = crate::writer_tests::Log::new(7, 1).bytes.clone();
    log.resize(units * UNIT, 0);
    for u in 1..units {
        let at = u * UNIT;
        let length = (log.len() - at - 32) as u32;
        log[at..at + 4].copy_from_slice(&length.to_le_bytes());
        log[at + 4..at + 8].copy_from_slice(&(!length).to_le_bytes());
    }
    files.insert(0, reservation.slot());
    files.insert(1, manifest.slot());
    files.insert(2, log);
    let started = std::time::Instant::now();
    let rust = crate::read(&files);
    let rust_time = started.elapsed();
    let started = std::time::Instant::now();
    let k = crate::adapter::read(&files);
    let k_time = started.elapsed();
    std::println!("claimed log: Rust {}", g_outcome(&rust));
    assert_eq!(g_outcome(&rust), g_outcome(&k));
    assert!(matches!(rust, Outcome::Store(_)), "the claimed log must reach the witness scan");
    assert_eq!(rust, k);
    std::println!("claimed log of {units} units matched: Rust {rust_time:?}, K {k_time:?}");
    assert!(k_time.as_secs() < 60, "K took {k_time:?}");
}
