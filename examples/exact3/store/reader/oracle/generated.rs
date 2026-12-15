
// Seeded native images, read by the Rust reader and by K in one process.
// Appended to native_chain_tests.rs by oracle/generated.sh, so it builds its
// inputs with the crate's own test helpers and checksums; every answer is
// compared whole (AUDIT findings 1, 4 and 8; WORKAROUNDS R11).
//
// Each image is a sound store, built from parts, value files, overflow lists,
// part tables of one or two levels, roots, heads and a log of commits, and
// then edited: a field rewritten under resealed checksums, a byte flipped with
// no reseal, a file cut or dropped. The same image is read through
// read_native, read_native_synced, native_head, read_native_moving and
// native_log_end on each side.

struct GRng(u64);
impl GRng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next() % n }
    }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.below(v.len() as u64) as usize]
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
}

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

/// A part's entry value: a value held in the part, a delete, or a pointer.
#[derive(Clone, Debug)]
enum GVal {
    Put(Vec<u8>),
    Del,
    Ptr(u32, u64, u32, u32),
}

/// A format 1 run read `summed`: blocks closed by their checksum, each leaf
/// entry stating it after the filter; one leaf page. Returns the bytes and the
/// footer checksum a table states.
fn g_part(entries: &[(Vec<u8>, GVal)], last: u64, per_block: usize, deletes_stated: Option<u64>) -> (Vec<u8>, u32) {
    let mut bytes = crate::writer_tests::header(3, 0);
    let mut leaf = Vec::new();
    for block in entries.chunks(per_block.max(1)) {
        let at = bytes.len();
        let mut body = Vec::new();
        for (k, v) in block {
            body.extend((k.len() as u16).to_le_bytes());
            match v {
                GVal::Put(x) => {
                    body.extend((x.len() as u32).to_le_bytes());
                    body.extend(k);
                    body.extend(x);
                }
                GVal::Del => {
                    body.extend(u32::MAX.to_le_bytes());
                    body.extend(k);
                }
                GVal::Ptr(file, off, len, sum) => {
                    body.extend((1u32 << 31 | 20).to_le_bytes());
                    body.extend(k);
                    body.extend(file.to_le_bytes());
                    body.extend(off.to_le_bytes());
                    body.extend(len.to_le_bytes());
                    body.extend(sum.to_le_bytes());
                }
            }
        }
        let sum = crc(&body);
        bytes.extend(&body);
        bytes.extend(sum.to_le_bytes());
        let filter = crate::writer_tests::filter(block.iter().map(|(k, _)| k));
        leaf.extend((block[0].0.len() as u16).to_le_bytes());
        leaf.extend((at as u64).to_le_bytes());
        leaf.extend(((bytes.len() - at) as u32).to_le_bytes());
        leaf.extend(filter);
        leaf.extend(sum.to_le_bytes());
        leaf.extend(&block[0].0);
    }
    let index_at = bytes.len();
    let page_sum = crc(&leaf);
    bytes.extend(&leaf);
    bytes.extend(page_sum.to_le_bytes());
    let footer_at = bytes.len();
    let longest = entries.iter().map(|e| e.0.len()).max().unwrap_or(0) as u64;
    let deletes = entries.iter().filter(|e| matches!(e.1, GVal::Del)).count() as u64;
    bytes.extend(((footer_at - index_at) as u32).to_le_bytes());
    bytes.extend(((footer_at - index_at) as u16).to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(page_sum.to_le_bytes());
    bytes.extend((entries.len() as u64 | longest << 48).to_le_bytes());
    bytes.extend(deletes_stated.unwrap_or(deletes).to_le_bytes());
    bytes.extend(last.to_le_bytes());
    let sum = crc(&bytes[footer_at..]);
    bytes.extend(sum.to_le_bytes());
    (bytes, sum)
}

#[derive(Clone, Debug)]
struct GPart {
    first: Vec<u8>,
    last: Vec<u8>,
    file: u32,
    offset: u64,
    length: u32,
    checksum: u32,
    rows: u64,
    deletes: u64,
    values: u64,
    named: u64,
}

fn g_key(k: &[u8]) -> Vec<u8> {
    let mut b = (k.len() as u16).to_le_bytes().to_vec();
    b.extend(k);
    b
}

/// A part table page of `level`: leaf entries name parts, upper entries name
/// child pages (key, file, offset, sum).
fn g_table_page(level: u8, parts: &[GPart], children: &[(Vec<u8>, u32, u64, u32)], pad: &[u8]) -> Vec<u8> {
    let mut p = vec![0u8; PAGE_HEAD];
    p[0] = level;
    let count = if level == 0 { parts.len() } else { children.len() };
    p[2..4].copy_from_slice(&(count as u16).to_le_bytes());
    p[4..4 + pad.len()].copy_from_slice(pad);
    if level == 0 {
        for t in parts {
            p.extend(g_key(&t.first));
            p.extend(g_key(&t.last));
            p.extend(t.file.to_le_bytes());
            p.extend(t.offset.to_le_bytes());
            p.extend(t.length.to_le_bytes());
            p.extend(t.checksum.to_le_bytes());
            p.extend(t.rows.to_le_bytes());
            p.extend(t.deletes.to_le_bytes());
            p.extend([0; 24]);
            p.extend(t.values.to_le_bytes());
            p.extend(t.named.to_le_bytes());
        }
    } else {
        for (k, file, off, sum) in children {
            p.extend(g_key(k));
            p.extend(file.to_le_bytes());
            p.extend(off.to_le_bytes());
            p.extend(sum.to_le_bytes());
            p.extend([0; 56]);
        }
    }
    p.resize(PAGE - 4, 0);
    let sum = crc(&p);
    p.extend(sum.to_le_bytes());
    p
}

fn g_run_header(kind: u8, id: u64) -> Vec<u8> {
    let mut h = MAGIC.to_vec();
    h.extend([2, 0, RUN, 12]);
    let sum = crc(&h);
    h.extend(sum.to_le_bytes());
    h.push(kind);
    h.resize(36, 0);
    h.extend(STORE);
    h.extend(id.to_le_bytes());
    let sum = crc32(&[&h]);
    h.extend(sum.to_le_bytes());
    h
}

/// A run-file list page of `level` (leaf entries: number, id, end, referenced).
fn g_list_page(level: u8, entries: &[(u32, u64, u64, u64)]) -> Vec<u8> {
    let mut p = vec![0x40 + level, 0];
    p.extend((entries.len() as u16).to_le_bytes());
    p.extend(STORE);
    for &(n, id, end, r) in entries {
        p.extend(n.to_le_bytes());
        p.extend(id.to_le_bytes());
        p.extend(end.to_le_bytes());
        p.extend(r.to_le_bytes());
    }
    p.resize(PAGE - 4, 0);
    let sum = crc(&p);
    p.extend(sum.to_le_bytes());
    p
}

/// What an edit of a sound parts image changes. Each changes one rule.
const G_PART_EDITS: u64 = 30;

struct GStore {
    files: BTreeMap<String, Vec<u8>>,
    root: GSlot,
    commit: u64,
}

/// A store of parts: runs of parts in run files, their tables, value files and
/// sometimes an overflow list; its root's layout names them.
fn g_parts_store(r: &mut GRng, edit: Option<u64>) -> GStore {
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let nparts = 1 + r.below(3) as u32;
    let nvalues = r.below(3) as u32;
    let mut numbers: Vec<u32> = Vec::new();
    while numbers.len() < (nparts + nvalues) as usize {
        let n = 3 + r.below(70) as u32;
        if !numbers.contains(&n) {
            numbers.push(n);
        }
    }
    let part_files: Vec<u32> = numbers[..nparts as usize].to_vec();
    let value_files: Vec<u32> = numbers[nparts as usize..].to_vec();
    let mut body: BTreeMap<u32, Vec<u8>> = BTreeMap::new();
    let mut kind: BTreeMap<u32, u8> = BTreeMap::new();
    let mut idents: BTreeMap<u32, u64> = BTreeMap::new();
    for &n in &part_files {
        body.insert(n, vec![0; UNIT]);
        kind.insert(n, 0);
        idents.insert(n, 100 + u64::from(n));
    }
    for &n in &value_files {
        body.insert(n, vec![0; UNIT]);
        kind.insert(n, 1);
        idents.insert(n, 100 + u64::from(n));
    }
    let mut referenced: BTreeMap<u32, u64> = BTreeMap::new();
    let nruns = 1 + r.below(3) as usize;
    let mut commit = 0u64;
    let mut tables: Vec<(u32, u64, u32)> = Vec::new();
    let mut alphabet = 1u8;
    let e = edit.unwrap_or(u64::MAX);
    for run_index in 0..nruns {
        let nparts_here = 1 + r.below(3) as usize;
        let mut parts: Vec<GPart> = Vec::new();
        let mut lo = if r.chance(50) { alphabet } else { 1 + r.below(8) as u8 };
        for pi in 0..nparts_here {
            let count = 1 + r.below(5) as usize;
            let mut keys: Vec<Vec<u8>> = Vec::new();
            for _ in 0..count {
                let mut k = vec![b'a' + lo % 26];
                if r.chance(60) {
                    k.push(b'0' + (r.below(10) as u8));
                }
                if r.chance(10) {
                    k.extend(vec![b'z'; r.below(30) as usize]);
                }
                if !keys.contains(&k) {
                    keys.push(k);
                }
                if r.chance(40) {
                    lo = lo.wrapping_add(1);
                }
            }
            keys.sort();
            lo = lo.wrapping_add(1 + r.below(2) as u8);
            let mut entries: Vec<(Vec<u8>, GVal)> = Vec::new();
            let mut values = 0u64;
            let mut named = 0u64;
            for (ki, k) in keys.iter().enumerate() {
                let v = match r.below(10) {
                    0 | 1 if !value_files.is_empty() => {
                        let vf = r.pick(&value_files);
                        let len = 1 + r.below(300) as u32;
                        let data: Vec<u8> = (0..len).map(|i| (i as u8) ^ (r.next() as u8)).collect();
                        let file = body.get_mut(&vf).unwrap();
                        let at = file.len() as u64;
                        file.extend(&data);
                        let mut sum = crc(&data);
                        if e == 20 && ki == 0 { sum ^= 1; }
                        let mut stated = len;
                        if e == 21 && ki == 0 { stated = 0; }
                        if e == 22 && ki == 0 { stated = (MAX_BATCH + 1) as u32; }
                        let mut held_at = at;
                        if e == 23 && ki == 0 { held_at = 100; }
                        values += u64::from(stated);
                        named |= 1 << (vf % 64);
                        *referenced.entry(vf).or_default() += u64::from(stated);
                        GVal::Ptr(vf, held_at, stated, sum)
                    }
                    2 => GVal::Del,
                    _ => GVal::Put((0..r.below(40)).map(|i| i as u8 ^ 0x5a).collect()),
                };
                entries.push((k.clone(), v));
            }
            let deletes = entries.iter().filter(|x| matches!(x.1, GVal::Del)).count() as u64;
            let last = 1 + r.below(50);
            commit = commit.max(last);
            // A merge in progress: rows outside the interval are not the part's.
            let mut all = entries.clone();
            let (first_key, last_key) = (entries[0].0.clone(), entries[entries.len() - 1].0.clone());
            if r.chance(15) {
                all.insert(0, (vec![b'A'], GVal::Put(b"below".to_vec())));
            }
            let (bytes, checksum) = g_part(&all, last, 1 + r.below(3) as usize,
                if e == 24 && pi == 0 { Some(9) } else { None });
            let pf = r.pick(&part_files);
            let file = body.get_mut(&pf).unwrap();
            let offset = file.len() as u64;
            file.extend(&bytes);
            *referenced.entry(pf).or_default() += bytes.len() as u64;
            let mut part = GPart {
                first: first_key,
                last: last_key,
                file: pf,
                offset,
                length: bytes.len() as u32,
                checksum,
                rows: entries.len() as u64,
                deletes,
                values,
                named,
            };
            if pi == 0 && run_index == 0 {
                match e {
                    0 => part.rows += 1,
                    1 => part.deletes += 1,
                    2 => part.values += 1,
                    3 => part.named ^= 1 << 40,
                    4 => part.checksum ^= 1,
                    5 => part.first = vec![b'0'],
                    6 => part.last.push(b'~'),
                    7 => part.offset = 64,
                    8 => part.length += 1,
                    9 => part.file = 999,
                    10 => part.rows = part.rows.wrapping_sub(1),
                    11 => part.deletes = part.deletes.wrapping_sub(1),
                    _ => {}
                }
            }
            parts.push(part);
        }
        if e == 12 && parts.len() > 1 {
            parts.swap(0, 1);
        }
        // The table: one leaf page, or two leaves under one upper page.
        let tf = r.pick(&part_files);
        let pad = if e == 13 { vec![1u8] } else { vec![] };
        let two = parts.len() > 1 && r.chance(40);
        let root_ref = if two {
            let split = 1 + r.below(parts.len() as u64 - 1) as usize;
            let mut children = Vec::new();
            for group in [&parts[..split], &parts[split..]] {
                let page = g_table_page(if e == 14 { 3 } else { 0 }, group, &[], &pad);
                let file = body.get_mut(&tf).unwrap();
                let off = file.len() as u64;
                let sum = u32_at(&page, PAGE - 4).unwrap();
                file.extend(&page);
                *referenced.entry(tf).or_default() += PAGE as u64;
                let key = if e == 15 { b"!".to_vec() } else { group[0].first.clone() };
                children.push((key, tf, off, sum));
            }
            let page = g_table_page(1, &[], &children, &[]);
            let file = body.get_mut(&tf).unwrap();
            let off = file.len() as u64;
            let sum = u32_at(&page, PAGE - 4).unwrap();
            file.extend(&page);
            *referenced.entry(tf).or_default() += PAGE as u64;
            (tf, off, sum)
        } else {
            let page = g_table_page(if e == 14 { 33 } else { 0 }, &parts, &[], &pad);
            let file = body.get_mut(&tf).unwrap();
            let off = file.len() as u64;
            let sum = u32_at(&page, PAGE - 4).unwrap();
            file.extend(&page);
            *referenced.entry(tf).or_default() += PAGE as u64;
            (tf, off, sum)
        };
        let mut root_ref = root_ref;
        if e == 16 && run_index == 0 {
            root_ref.2 ^= 1;
        }
        tables.push(root_ref);
        alphabet = alphabet.wrapping_add(3);
    }
    if e == 17 {
        commit = commit.saturating_sub(1);
    }
    // The file list: every run file, sorted, with its published end and referenced bytes.
    let mut list: Vec<(u32, u64, u64, u64)> = Vec::new();
    for (&n, b) in &body {
        let mut end = b.len() as u64;
        if e == 18 && n == part_files[0] { end -= 1; }
        let mut refd = referenced.get(&n).copied().unwrap_or(0);
        if e == 19 && n == part_files[0] { refd += 1; }
        if e == 25 && kind[&n] == 1 { refd += 1; }
        let stated = if kind[&n] == 1 { end | VALUES } else { end };
        let stated = if e == 26 && n == part_files[0] { stated | VALUES } else { stated };
        list.push((n, idents[&n], stated, refd));
    }
    if e == 27 && list.len() > 1 {
        list.swap(0, 1);
    }
    // An overflow list holds some entries when the store asks for one.
    let mut overflow: Option<(u32, u64, u32, u32)> = None;
    if list.len() > 1 && (r.chance(25) || e == 28 || e == 29) {
        let lf = part_files[0];
        let moved: Vec<_> = list.split_off(list.len() - 1 - r.below(list.len() as u64 - 1) as usize);
        let page = g_list_page(0, &moved);
        let file = body.get_mut(&lf).unwrap();
        let off = file.len() as u64;
        let sum = u32_at(&page, PAGE - 4).unwrap();
        file.extend(&page);
        // The page lies in its file and inside the end the list states for it.
        for entry in list.iter_mut().chain([].iter_mut()) {
            if entry.0 == lf {
                entry.2 = (file.len() as u64) | (entry.2 & VALUES);
            }
        }
        let mut count = moved.len() as u32;
        if e == 28 { count += 1; }
        let sum = if e == 29 { sum ^ 1 } else { sum };
        overflow = Some((lf, off, sum, count));
        // The list's own entry for lf, when it moved to the overflow, keeps its old end.
        if moved.iter().any(|m| m.0 == lf) {
            overflow = None;
            list.extend(moved);
            list.sort_by_key(|f| f.0);
        }
    }
    let mut layout = Vec::new();
    for t in tables.iter().take(6) {
        layout.extend(t.0.to_le_bytes());
        layout.extend(t.1.to_le_bytes());
        layout.extend(t.2.to_le_bytes());
    }
    layout.resize(96, 0);
    layout.extend((list.len() as u32).to_le_bytes());
    for &(n, id, end, refd) in &list {
        layout.extend(n.to_le_bytes());
        layout.extend(id.to_le_bytes());
        layout.extend(end.to_le_bytes());
        layout.extend(refd.to_le_bytes());
    }
    if let Some((f, off, sum, count)) = overflow {
        layout.extend(f.to_le_bytes());
        layout.extend(off.to_le_bytes());
        layout.extend(sum.to_le_bytes());
        layout.extend(count.to_le_bytes());
    }
    for (&n, b) in &body {
        let mut file = b.clone();
        let header = g_run_header(kind[&n], idents[&n]);
        file[..RUN_HEADER].copy_from_slice(&header);
        files.insert(format!("r{n}"), file);
    }
    let live = GSeg { log: 2, file: 2, id: 6, frame: UNIT as u64, first: commit + 1, epoch: 1 };
    let root = GSlot {
        kind: ROOT,
        store: STORE,
        generation: 1,
        epoch: 1,
        next: 200,
        flags: 0,
        segs: [GSeg::default(), live],
        frozen_end: 0,
        commit,
        root: 0,
        ends: [0, 0],
        durable: 0,
        layout,
    };
    files.insert("l2".into(), first_unit(&ids(6)));
    GStore { files, root, commit }
}

/// A store of commits: a log of strict and relaxed records in native group
/// frames, under one root with no parts.
fn g_log_store(r: &mut GRng) -> (GStore, Vec<usize>) {
    let ids6 = ids(6);
    let mut log = first_unit(&ids6);
    let mut place = begin(&mut log, &ids6, 0xA);
    let mut view = crate::writer_tests::Log::new(1, 1);
    let commits = r.below(5) as usize;
    let mut ends = vec![place];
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
        place = copied(&mut log, &ids6, 0xA, place, range.start, &data);
        ends.push(place);
    }
    log.resize(log.len().next_multiple_of(UNIT), 0);
    let live = GSeg { log: 2, file: 2, id: 6, frame: UNIT as u64, first: 1, epoch: 1 };
    let mut layout = vec![0u8; 96];
    layout.extend(0u32.to_le_bytes());
    let root = GSlot {
        kind: ROOT,
        store: STORE,
        generation: 1,
        epoch: 1,
        next: 3,
        flags: 0,
        segs: [GSeg::default(), live],
        frozen_end: 0,
        commit: 0,
        root: 0,
        ends: [0, 0],
        durable: 0,
        layout,
    };
    let mut files = BTreeMap::new();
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

fn g_outcome(o: &Outcome) -> String {
    match o {
        Outcome::Store(s) => format!("Store({} rows, last {}, epoch {}, runs {:?}, logs {:?})", s.rows.len(), s.last_commit, s.epoch, s.runs, s.logs),
        other => format!("{other:?}"),
    }
}

fn g_k<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| {
        e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| format!("{s}"))).unwrap_or_default()
    })
}

/// Writes a case in the form oracle/images.py reads.
fn g_emit(out: &mut std::fs::File, mode: u32, image: &Image, outcome: &Outcome) {
    use std::io::Write;
    let (status, bytes) = crate::kcheck::expected(outcome);
    let s = selector();
    writeln!(out, "{mode} {status} 0 {} 0 {}", bytes.len(), image.len()).unwrap();
    out.write_all(&s).unwrap();
    out.write_all(&bytes).unwrap();
    for (k, v) in image {
        writeln!(out, "{} {}", k.len(), v.len()).unwrap();
        out.write_all(k.as_bytes()).unwrap();
        out.write_all(v).unwrap();
    }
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
    let mut differences: Vec<String> = Vec::new();
    let mut calls = 0u64;
    let mut stores = 0u64;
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
        let mut compare = |what: &str, mode: u32, rust: Outcome, k: Result<Outcome, String>, image: &Image, interesting: bool| {
            calls += 1;
            match k {
                Ok(k) if k == rust => {
                    if matches!(rust, Outcome::Store(_)) { stores += 1; }
                    let class = (mode, format!("{:?}", crate::kcheck::expected(&rust).0), edit.unwrap_or(99) * 100 + u64::from(flipped.is_some()));
                    let seen = classes.entry(class).or_default();
                    *seen += 1;
                    let small = image.values().map(Vec::len).sum::<usize>() < 60_000;
                    if let Some(out) = out.as_mut() {
                        let wanted = *seen <= 2 || (interesting && interesting_kept < 120);
                        if wanted && small && mode <= 1 && kept < 520 {
                            g_emit(out, mode, image, &rust);
                            kept += 1;
                            interesting_kept += u64::from(interesting && *seen > 2);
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
        let k = g_k(|| crate::adapter::native(7, &s, &image, 0));
        compare("read_native", 0, plain.clone(), k, &image, false);
        // Where the synced reader answers otherwise than the plain one, the heads decided.
        let rust = read_native_synced(7, &s, &image);
        let interesting = rust != plain;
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
        compare("read_native_moving", 3, rust, k, &image, false);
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
        if let Some(log) = image.get("l2") {
            let n = log.len() as u64;
            for from in [UNIT as u64, r.pick(&ends) as u64, n, n + 1 + r.below(1 << 33), r.below(n + 1)] {
                calls += 1;
                let rust = native_log_end(STORE, 6, from as usize, log);
                match g_k(|| crate::adapter::end(STORE, 6, from as usize, log)) {
                    Ok(k) if k == rust => {}
                    k => differences.push(format!("image {i}: native_log_end({from}) Rust {rust:?} K {k:?}")),
                }
            }
        }
    }
    let reached: std::collections::BTreeSet<_> = classes.keys().map(|c| c.1.clone()).collect();
    std::println!("outcome classes reached: {reached:?}");
    std::println!("{kept} generated cases written");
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
