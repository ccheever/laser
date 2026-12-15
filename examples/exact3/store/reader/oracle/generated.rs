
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
    for (j, image) in g_audit_images().iter().chain(&g_counter_images()).enumerate() {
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
                        if wanted && small && mode <= 1 && kept < 1600 {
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
