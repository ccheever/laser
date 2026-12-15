// Builders of the logs, roots and heads of a native image, and the slot
// edits applied under resealed checksums.

#[derive(Clone, Copy, Default, Debug)]
struct GSeg {
    log: u32,
    file: u32,
    id: u64,
    frame: u64,
    first: u64,
    epoch: u64,
}

#[derive(Clone, Debug)]
struct GSlot {
    kind: u8,
    store: [u8; 16],
    generation: u64,
    epoch: u64,
    next: u32,
    flags: u32,
    segs: [GSeg; 2],
    frozen_end: u64,
    commit: u64,
    root: u64,
    ends: [u64; 2],
    durable: u64,
    layout: Vec<u8>,
}

impl GSlot {
    fn render(&self) -> Vec<u8> {
        let mut b = MAGIC.to_vec();
        b.extend([VERSION, 0, self.kind, 0]);
        let sum = crc(&b);
        b.extend(sum.to_le_bytes());
        b.extend(self.store);
        b.extend(self.generation.to_le_bytes());
        b.extend(self.epoch.to_le_bytes());
        b.extend(self.next.to_le_bytes());
        b.extend(self.flags.to_le_bytes());
        for s in &self.segs {
            b.extend(s.log.to_le_bytes());
            b.extend(s.file.to_le_bytes());
            b.extend(s.id.to_le_bytes());
            b.extend(s.frame.to_le_bytes());
            b.extend(s.first.to_le_bytes());
            b.extend(s.epoch.to_le_bytes());
        }
        b.extend(self.frozen_end.to_le_bytes());
        b.extend(self.commit.to_le_bytes());
        if self.kind == HEAD {
            b.extend(self.root.to_le_bytes());
            b.extend(self.ends[0].to_le_bytes());
            b.extend(self.ends[1].to_le_bytes());
            b.extend(self.durable.to_le_bytes());
        }
        b.extend(&self.layout);
        b.resize(UNIT - 4, 0);
        b.truncate(UNIT - 4);
        let sum = crc32(&[&b]);
        b.extend(sum.to_le_bytes());
        b
    }
}

/// A store of commits: a log of strict and relaxed records in native group
/// frames, under one root with no parts.
fn g_log_store(r: &mut GRng) -> (GStore, Vec<usize>) {
    g_log_store_of(r, None)
}

/// A segment frame for log `number` at `at`, and its copy a unit later, opening
/// a segment whose view begins with format 1's first unit for `epoch`, `first`.
fn g_segment(log: &mut Vec<u8>, ids: &[u8; 24], session: u64, at: usize, number: u32, epoch: u64, first: u64) -> usize {
    let mut data = vec![0; HOST];
    data[0] = SEGMENT;
    data[8..16].copy_from_slice(&(at as u64).to_le_bytes());
    data[24..28].copy_from_slice(&number.to_le_bytes());
    data[32..68].copy_from_slice(&engine_unit(epoch, first)[..36]);
    lay(log, at, FIRST, ids, session, at, usize::MAX, &data);
    data[1] = 1;
    lay(log, at + UNIT, FIRST, ids, session, at, usize::MAX, &data);
    log.resize(at + 4 * UNIT, 0);
    at + 4 * UNIT
}

/// Commits of format 1 records laid as copied groups from `place`; each place after.
fn g_commits(r: &mut GRng, log: &mut Vec<u8>, ids: &[u8; 24], mut place: usize, view: &mut crate::writer_tests::Log, commits: usize, ends: &mut Vec<usize>) -> usize {
    for c in 0..commits {
        let n = 1 + r.below(3);
        let batch: Vec<crate::writer_tests::Entry> = (0..n)
            .map(|i| {
                let key = vec![b'k', b'0' + (r.below(6) as u8), i as u8 + b'a'];
                let value = if r.chance(15) { None } else { Some(vec![c as u8; r.below(60) as usize]) };
                (key, value)
            })
            .collect();
        if r.chance(50) {
            view.strict(&batch);
        } else {
            view.relaxed(&batch);
        }
        let range = view.records.last().unwrap().clone();
        let data = view.bytes[range.clone()].to_vec();
        place = copied(log, ids, 0xA, place, range.start, &data);
        ends.push(place);
    }
    place
}

/// A store of commits under one root with no parts: one log segment; or a
/// frozen and a live segment in one file; or each in its own file, the frozen
/// one to the end the root names.
fn g_log_store_of(r: &mut GRng, fixed: Option<usize>) -> (GStore, Vec<usize>) {
    let shape = if fixed.is_some() { 0 } else { r.pick(&[0u8, 0, 1, 2]) };
    let ids6 = ids(6);
    let mut log = first_unit(&ids6);
    let mut place = begin(&mut log, &ids6, 0xA);
    let mut view = crate::writer_tests::Log::new(1, 1);
    let commits = fixed.unwrap_or(r.below(5) as usize);
    let mut ends = vec![place];
    place = g_commits(r, &mut log, &ids6, place, &mut view, commits, &mut ends);
    let mut files = BTreeMap::new();
    let mut frozen = GSeg::default();
    let mut frozen_end = 0;
    let mut live = GSeg { log: 2, file: 2, id: 6, frame: UNIT as u64, first: 1, epoch: 1 };
    if shape != 0 {
        // The frozen view is padded, as a writer leaves it before it moves on.
        view.pad();
        let epoch = 1 + r.below(2);
        let first = view.next;
        frozen = live;
        let mut next_view = crate::writer_tests::Log::new(epoch, first);
        let more = r.below(4) as usize;
        if shape == 1 {
            let at = place.next_multiple_of(UNIT);
            ends.push(at);
            let p = g_segment(&mut log, &ids6, 0xA, at, 3, epoch, first);
            ends.push(p);
            g_commits(r, &mut log, &ids6, p, &mut next_view, more, &mut ends);
            live = GSeg { log: 3, file: 2, id: 6, frame: at as u64, first, epoch };
        } else {
            log.resize(place.next_multiple_of(UNIT), 0);
            frozen_end = log.len() as u64;
            if r.chance(20) { frozen_end += UNIT as u64 * r.pick(&[1u64, 2]); }
            let ids7 = ids(7);
            let mut other = first_unit(&ids7);
            let p = g_segment(&mut other, &ids7, 0xB, UNIT, 3, epoch, first);
            let mut other_ends = vec![p];
            g_commits(r, &mut other, &ids7, p, &mut next_view, more, &mut other_ends);
            other.resize(other.len().next_multiple_of(UNIT), 0);
            files.insert("l3".into(), other);
            live = GSeg { log: 3, file: 3, id: 7, frame: UNIT as u64, first, epoch };
        }
        if r.chance(10) { frozen.log = r.pick(&[3u32, 4]); }
    }
    log.resize(log.len().next_multiple_of(UNIT), 0);
    let mut layout = vec![0u8; 96];
    layout.extend(0u32.to_le_bytes());
    let root = GSlot {
        kind: ROOT,
        store: STORE,
        generation: 1,
        epoch: 1,
        next: if shape == 0 { 3 } else { 4 + r.below(2) as u32 },
        flags: 0,
        segs: [frozen, live],
        frozen_end,
        commit: 0,
        root: 0,
        ends: [0, 0],
        durable: 0,
        layout,
    };
    files.insert("l2".into(), log);
    (GStore { files, root, commit: 0 }, ends)
}

/// Roots in the three root slots and heads in the four head slots, around the
/// store's root, then edits of their fields under resealed checksums.
fn g_slots(r: &mut GRng, store: &GStore, ends: &[usize]) -> Vec<u8> {
    let mut roots: Vec<GSlot> = Vec::new();
    let base_gen = 1 + r.below(6);
    let mut root = store.root.clone();
    root.generation = base_gen;
    roots.push(root.clone());
    // Older roots, some of them another store's or with other fields.
    for _ in 0..r.below(3) {
        let mut o = store.root.clone();
        o.generation = r.below(base_gen + 3);
        if r.chance(20) { o.store = [8; 16]; }
        if r.chance(20) { o.commit = u64::MAX; }
        if r.chance(20) { o.layout = vec![0u8; 100]; }
        roots.push(o);
    }
    let mut heads: Vec<GSlot> = Vec::new();
    let log_len = store.files.get("l2").map_or(0, |l| l.len()) as u64;
    let present: Vec<u64> = roots.iter().map(|r| r.generation).collect();
    let top = present.iter().copied().max().unwrap_or(0);
    for _ in 0..r.below(5) {
        let mut h = store.root.clone();
        h.kind = HEAD;
        h.generation = base_gen + r.below(6);
        // The root a head names: one present, one between or below them, or one above all.
        h.root = match r.below(8) {
            0 | 1 => top + 1 + r.below(3),
            2 => r.below(top + 1),
            3 => r.pick(&present),
            _ => base_gen,
        };
        let end = match r.below(6) {
            0 | 1 => r.pick(ends) as u64,
            2 => UNIT as u64 * r.below(8),
            3 => log_len + 4096,
            _ => log_len,
        };
        h.ends = [0, end];
        if h.segs[0].log != 0 {
            h.ends = if h.segs[0].file == h.segs[1].file { [end, end] } else { [r.pick(&[h.frozen_end, h.frozen_end + UNIT as u64, end]), end] };
            if r.chance(10) { h.ends[0] = h.ends[0].wrapping_add(UNIT as u64); }
        }
        h.flags = r.pick(&[0, 2, 2, 1, 3]);
        heads.push(h);
    }
    // Each head's durable generation: another head's, so that it has a predecessor,
    // or none, or one no head holds.
    let gens: Vec<u64> = heads.iter().map(|h| h.generation).collect();
    for h in heads.iter_mut() {
        let lower: Vec<u64> = gens.iter().copied().filter(|&g| g < h.generation).collect();
        h.durable = match r.below(4) {
            0 | 1 if !lower.is_empty() => r.pick(&lower),
            2 => r.below(h.generation.max(1)),
            _ => 0,
        };
    }
    let mut units: Vec<Vec<u8>> = vec![vec![0u8; UNIT]; SLOTS];
    let mut places: Vec<usize> = (0..3).collect();
    for root in &roots {
        let at = places.remove(r.below(places.len() as u64) as usize);
        units[at] = root.render();
    }
    let mut places: Vec<usize> = (3..7).collect();
    for h in &heads {
        let at = places.remove(r.below(places.len() as u64) as usize);
        units[at] = h.render();
    }
    // A field rewritten under resealed checksums.
    if r.chance(35) {
        let u = r.below(7) as usize;
        if units[u].iter().any(|&b| b != 0) {
            let field = r.pick(&[32usize, 40, 48, 52, 56, 60, 64, 72, 80, 88, 96, 100, 104, 112, 120, 128, 136, 144, 152, 160, 168, 176, 248]);
            let width = if field == 48 || field == 52 || field == 56 || field == 60 || field == 96 || field == 100 || field == 248 { 4 } else { 8 };
            let v: u64 = match r.below(6) {
                0 => 0,
                1 => u64::MAX,
                2 => 4096 * r.below(10),
                3 => r.below(8),
                4 => u64::from(u32::MAX),
                _ => r.next(),
            };
            units[u][field..field + width].copy_from_slice(&v.to_le_bytes()[..width]);
            let sum = crc32(&[&units[u][..UNIT - 4]]);
            units[u][UNIT - 4..].copy_from_slice(&sum.to_le_bytes());
        }
    }
    units.concat()
}

/// Whether the newest head, or the durable head it names, names a root above
/// every valid root: the case where the synced reader reads the newest root whole.
fn g_above(slots: &[u8]) -> bool {
    if slots.len() != SLOTS * UNIT {
        return false;
    }
    let Ok(Some(h)) = newer_head(&STORE, slots) else { return false };
    let roots: Vec<u64> = slots[..3 * UNIT].chunks_exact(UNIT).filter_map(root_generation).collect();
    let prior = slots[3 * UNIT..].chunks_exact(UNIT).filter_map(|u| head_slot(u, &STORE))
        .find(|p| p.generation == h.durable && p.root != h.root);
    roots.iter().all(|&g| g < h.root) || prior.is_some_and(|p| roots.iter().all(|&g| g < p.root))
}
