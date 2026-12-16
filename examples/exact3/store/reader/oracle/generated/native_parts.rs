// Builders of the parts half of a native image: runs of parts, part tables,
// run-file lists, value files and the edits that each break one rule.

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

/// A leaf page whose count states five entries where four (of 1,000 bytes)
/// and the first key of a fifth fill its body, or all of it but one byte
/// (fixed edits 36 and 37): the fifth entry's second key length does not fit.
fn g_full_leaf(short: bool) -> Vec<u8> {
    let entry = || GPart {
        first: vec![b'a'; 460], last: vec![b'b'; 460], file: 3, offset: UNIT as u64, length: 0,
        checksum: 0, rows: 0, deletes: 0, values: 0, named: 0,
    };
    let mut page = g_table_page(0, &[entry(), entry(), entry(), entry()], &[], &[]);
    let key = if short { 29usize } else { 30 };
    let at = PAGE_HEAD + 4000;
    page[at..at + 2].copy_from_slice(&(key as u16).to_le_bytes());
    page[at + 2..at + 2 + key].fill(b'c');
    page[2..4].copy_from_slice(&5u16.to_le_bytes());
    let sum = crc(&page[..PAGE - 4]);
    page[PAGE - 4..].copy_from_slice(&sum.to_le_bytes());
    page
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
const G_PART_EDITS: u64 = 35;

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
    // Fixed edits past G_PART_EDITS (g_part_edit_images): a listed value file
    // (35) or run file (38) of its header alone, 64 bytes, its end 64.
    let e = edit.unwrap_or(u64::MAX);
    if e == 35 || e == 38 {
        body.insert(90, vec![0; RUN_HEADER]);
        kind.insert(90, if e == 35 { 1 } else { 0 });
        idents.insert(90, 190);
    }
    let nruns = 1 + r.below(3) as usize;
    let mut commit = 0u64;
    let mut tables: Vec<(u32, u64, u32)> = Vec::new();
    let mut alphabet = 1u8;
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
            let (mut bytes, mut checksum) = g_part(&all, last, 1 + r.below(3) as usize,
                if e == 24 && pi == 0 { Some(9) } else { None });
            // A part's header damaged, its footer's depth zero or its last commit above
            // the root's, alone and together: Rust reads the footer and the commit bound
            // before the header (AUDIT round 2, finding 10).
            if pi == 0 && run_index == 0 && (30..35).contains(&e) {
                if e <= 32 { bytes[0] ^= 1; }
                let footer_at = bytes.len() - 40;
                if e == 30 || e == 33 { bytes[footer_at + 6..footer_at + 8].copy_from_slice(&0u16.to_le_bytes()); }
                if e == 31 || e == 34 { bytes[footer_at + 28..footer_at + 36].copy_from_slice(&999u64.to_le_bytes()); }
                checksum = crc(&bytes[footer_at..footer_at + 36]);
                bytes[footer_at + 36..].copy_from_slice(&checksum.to_le_bytes());
            }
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
        let two = parts.len() > 1 && r.chance(40) && !(36..=37).contains(&e);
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
            let page = if (36..=37).contains(&e) && run_index == 0 { g_full_leaf(e == 37) } else { g_table_page(if e == 14 { 33 } else { 0 }, &parts, &[], &pad) };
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
