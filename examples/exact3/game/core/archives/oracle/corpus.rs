// Systematic edits of real and boundary roots, deltas and saves, each
// labelled with the unmodified Rust answer. Prints the K constants that
// oracle/corpus_tests.lsrk replays through the K pipeline. The edit order
// here and in corpus_tests.lsrk is the same enumeration (see `edits`).
use exact_game_core::{
    assemble_autosave, compact_save, components,
    data::{DecodeError, Hasher, Writer},
    AutosaveTracker, Data, Game, Identity, Input, LoadError, Registration, Sim, World, CHANCE_ID,
};
use exact_game_durable::{FaultStore, Store};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.corpus.Pos")]
struct Pos {
    x: f32,
    id: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.corpus.Mover")]
struct Mover;
#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.corpus.Weather")]
struct Weather {
    wind: i32,
}
#[derive(Clone, Copy, Debug, PartialEq, Data)]
#[data(name = "archives.corpus.Unused")]
struct Unused {
    flag: u64,
}
components! { saved: [Pos, Mover], resources: [Weather, Unused], }
struct G<const ROWS: usize>;
impl<const ROWS: usize> Game for G<ROWS> {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new().list(list()).page_rows(ROWS)
    }
    fn setup(w: &mut World, total: &u32) {
        for i in 0..*total {
            let e = w.spawn(Pos {
                x: (i % 7) as f32,
                id: i,
            });
            if i % 40 == 0 {
                w.insert(e, Mover);
            }
        }
        w.insert_resource(Weather { wind: 7 });
    }
    fn tick(w: &mut World, _: &Input, _: &u32) {
        for (_, mut p) in w.query::<&mut Pos>().with::<Mover>().iter() {
            p.x += 1.5;
        }
    }
}

// Ten pages of one column, each rewritten in a scrambled order, so that the
// root references ten attempts out of attempt order. Wide is 1 KiB of zeros,
// past the compressor's 512-byte floor, so its resource section compresses;
// Mark is a unit value, stored as its presence flag alone.
mod many {
    use exact_game_core::{components, Data, Game, Input, Registration, World};
    #[derive(Clone, Copy, Debug, PartialEq, Data)]
    #[data(name = "archives.corpus.many.Cell")]
    pub struct Cell {
        pub v: u32,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Data)]
    #[data(name = "archives.corpus.many.Wide")]
    pub struct Wide {
        pub w: [u32; 256],
    }
    #[derive(Clone, Copy, Debug, PartialEq, Data)]
    #[data(name = "archives.corpus.many.Mark")]
    pub struct Mark;
    components! { saved: [Cell], resources: [Wide, Mark], }
    pub struct H;
    const ORDER: [u64; 9] = [5, 2, 7, 0, 8, 3, 6, 1, 4];
    impl Game for H {
        type Args = u32;
        fn registration() -> Registration {
            Registration::new().list(list()).page_rows(64)
        }
        fn setup(w: &mut World, n: &u32) {
            for i in 0..*n {
                w.spawn(Cell { v: i });
            }
            w.insert_resource(Wide { w: [0; 256] });
            w.insert_resource(Mark);
        }
        fn tick(w: &mut World, _: &Input, _: &u32) {
            let page = ORDER[(w.tick().0 % 9) as usize];
            for (e, mut c) in w.query::<&mut Cell>().iter() {
                if u64::from(e.index) / 64 == page {
                    c.v += 1;
                }
            }
        }
    }
}

fn hash(b: &[u8]) -> u64 {
    let mut h = Hasher::new();
    h.bytes(b);
    h.finish()
}
fn seal(root: &mut [u8]) {
    if root.len() >= 16 {
        let h = hash(&root[16..]);
        root[8..16].copy_from_slice(&h.to_le_bytes());
    }
}
fn k(name: &str, data: &[u8]) -> String {
    let mut s = format!("const {name}: Slice[u8]=b\"");
    for b in data {
        s.push_str(&format!("\\x{b:02x}"));
    }
    s.push_str("\"\n");
    s
}

// The same four edits are applied to every chosen byte.
fn op(v: u8, o: usize) -> u8 {
    [v.wrapping_add(1), v.wrapping_sub(1), 0, 255][o]
}
fn chosen(p: usize, len: usize) -> bool {
    p < 64 || p + 32 >= len || p % 13 == 0
}

/// Every edited root of one base, in replay order. Byte edits reseal from
/// offset 16, truncations reseal from length 16, one appended byte is sealed
/// and one is not, and every 97th body byte flips without resealing.
fn root_edits(root: &[u8]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for p in 0..root.len() {
        for o in 0..4 {
            let mut b = root.to_vec();
            b[p] = op(b[p], o);
            if p >= 16 {
                seal(&mut b);
            }
            out.push(b);
        }
    }
    for n in 0..root.len() {
        let mut b = root[..n].to_vec();
        seal(&mut b);
        out.push(b);
    }
    let mut b = root.to_vec();
    b.push(0);
    out.push(b.clone());
    seal(&mut b);
    out.push(b);
    let mut p = 16;
    while p < root.len() {
        let mut b = root.to_vec();
        b[p] ^= 1;
        out.push(b);
        p += 97;
    }
    out
}

/// Blob edits: for each blob, chosen bytes take each edit, then the blob is
/// cut to each chosen length.
fn blob_edits(blobs: &[(u64, Vec<u8>)]) -> Vec<Vec<(u64, Vec<u8>)>> {
    let mut out = Vec::new();
    for j in 0..blobs.len() {
        let len = blobs[j].1.len();
        for p in 0..len {
            if !chosen(p, len) {
                continue;
            }
            for o in 0..4 {
                let mut c = blobs.to_vec();
                c[j].1[p] = op(c[j].1[p], o);
                out.push(c);
            }
        }
        for n in 0..len {
            if !chosen(n, len) {
                continue;
            }
            let mut c = blobs.to_vec();
            c[j].1.truncate(n);
            out.push(c);
        }
    }
    out
}

fn save_edits(save: &[u8]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for p in 0..save.len() {
        if !chosen(p, save.len()) {
            continue;
        }
        for o in 0..4 {
            let mut b = save.to_vec();
            b[p] = op(b[p], o);
            out.push(b);
        }
    }
    // Every truncation: a cut inside any entry, shape or section.
    for n in 0..save.len() {
        out.push(save[..n].to_vec());
    }
    let mut b = save.to_vec();
    b.push(0);
    out.push(b);
    out
}

/// One table of distinct answers per base. Index 0 is the first answer
/// seen. Each entry is code, why, tag, at (u32) and id (u64): 15 bytes.
#[derive(Default)]
struct Table {
    rows: Vec<[u8; 15]>,
    seen: BTreeMap<[u8; 15], u16>,
    cases: Vec<u8>,
}
impl Table {
    fn add(&mut self, code: u8, why: u8, tag: u8, at: u32, id: u64) {
        let mut row = [0u8; 15];
        row[0] = code;
        row[1] = why;
        row[2] = tag;
        row[3..7].copy_from_slice(&at.to_le_bytes());
        row[7..15].copy_from_slice(&id.to_le_bytes());
        let n = self.rows.len();
        let i = *self.seen.entry(row).or_insert_with(|| {
            assert!(n < 65535);
            n as u16
        });
        if i as usize == n {
            self.rows.push(row);
        }
        self.cases.extend_from_slice(&i.to_le_bytes());
    }
    fn emit(&self, name: &str) -> String {
        let rows: Vec<u8> = self.rows.iter().flatten().copied().collect();
        k(&format!("{name}_TABLE"), &rows) + &k(&format!("{name}_CASES"), &self.cases)
    }
}

fn store(root: &[u8], blobs: &[(u64, Vec<u8>)]) -> FaultStore {
    let mut s = FaultStore::default();
    s.put("x-r-a", root).unwrap();
    for (key, b) in blobs {
        s.put(&format!("x-d-{key:016x}"), b).unwrap();
    }
    s
}
fn assembled(t: &mut Table, root: &[u8], blobs: &[(u64, Vec<u8>)]) -> bool {
    match assemble_autosave(&store(root, blobs), "x") {
        Ok(b) => {
            t.add(0, 0, 0, b.len() as u32, hash(&b));
            true
        }
        Err(exact_game_core::AutosaveError::NoCommittedRoot) => {
            t.add(1, 0, 0, 0, 0);
            false
        }
        Err(e) => panic!("unexpected {e:?}"),
    }
}
fn pack_blobs(blobs: &[(u64, Vec<u8>)]) -> Vec<u8> {
    let mut w = Vec::new();
    for (key, b) in blobs {
        w.extend_from_slice(&key.to_le_bytes());
        w.extend_from_slice(&(b.len() as u32).to_le_bytes());
        w.extend_from_slice(b);
    }
    w
}

fn root_base(name: &str, root: &[u8], blobs: &[(u64, Vec<u8>)], out: &mut String) -> usize {
    let mut t = Table::default();
    assert!(assembled(&mut t, root, blobs), "{name} base must assemble");
    let mut ok = 0;
    for r in root_edits(root) {
        ok += usize::from(assembled(&mut t, &r, blobs));
    }
    for b in blob_edits(blobs) {
        ok += usize::from(assembled(&mut t, root, &b));
    }
    let n = t.cases.len() / 2;
    eprintln!("{name}: {n} cases, {ok} assembled, {} answers", t.rows.len());
    out.push_str(&k(&format!("{name}_ROOT"), root));
    out.push_str(&k(&format!("{name}_BLOBS"), &pack_blobs(blobs)));
    out.push_str(&t.emit(name));
    n
}

fn refusal(t: &mut Table, e: LoadError) {
    match e {
        LoadError::Decode(DecodeError::End { at }) => t.add(1, 0, 0, at as u32, 0),
        LoadError::Decode(DecodeError::Invalid { at, what }) => {
            let why = match what {
                "a length within the bytes" => 2,
                "a count within the bytes" => 3,
                "UTF-8" => 4,
                "the end of the value" => 5,
                "a shape" => 6,
                "a shape nested at most 64 deep" => 7,
                "unique field tags; give each field its own tag" => 8,
                "a count whose entries fit in the remaining bytes" => 9,
                "resources in increasing id order; write each resource once in id order" => 11,
                "valid compact save section" => 12,
                _ => panic!("unmapped {what}"),
            };
            t.add(2, why, 0, at as u32, 0)
        }
        LoadError::DuplicateCapability { name } => t.add(2, 10, 0, 0, hash(name.as_bytes())),
        LoadError::UnknownStorage { id, storage } => t.add(10, 0, storage, 0, id),
        LoadError::DuplicateResource { id } => t.add(11, 0, 0, 0, id),
        LoadError::ContentSection { id } => t.add(12, 0, 0, 0, id),
        LoadError::NotASave => t.add(20, 0, 0, 0, 0),
        LoadError::Version { saved } => t.add(21, 0, 0, 0, saved.into()),
        LoadError::Chance { saved, .. } => t.add(22, 0, 0, 0, saved),
        e => panic!("unmapped {e:?}"),
    }
}
fn save_base(name: &str, save: &[u8], out: &mut String) -> usize {
    let mut t = Table::default();
    let mut ok = 0;
    for s in std::iter::once(save.to_vec()).chain(save_edits(save)) {
        match compact_save(&s) {
            Ok(b) => {
                ok += 1;
                t.add(0, 0, 0, b.len() as u32, hash(&b))
            }
            Err(e) => refusal(&mut t, e),
        }
    }
    let n = t.cases.len() / 2;
    eprintln!("{name}: {n} cases, {ok} compacted, {} answers", t.rows.len());
    out.push_str(&k(&format!("{name}_SAVE"), save));
    out.push_str(&t.emit(name));
    n
}

// A delta holding one uncompressed span whose raw bytes are `raw`.
fn delta(attempt: u64, raw: &[u8]) -> (Vec<u8>, u32, u32, u64) {
    let mut b = Vec::new();
    b.extend_from_slice(b"E3DL");
    b.extend_from_slice(&1u32.to_le_bytes());
    b.extend_from_slice(&attempt.to_le_bytes());
    let offset = b.len() as u32;
    b.push(0);
    b.extend_from_slice(&(raw.len() as u32).to_le_bytes());
    b.extend_from_slice(raw);
    let len = b.len() as u32 - offset;
    (b, offset, len, hash(raw))
}

/// A root written field by field. `gens` and `alive` repeat one span,
/// columns are empty leaves, resources are `absent` Absent entries then
/// one Content entry when `content`, then when `empty` one Present entry
/// whose span holds no raw bytes, and `caps` empty capabilities.
fn built(gens: usize, alive: usize, cols: usize, absent: usize, content: bool, empty: bool, caps: usize) -> (Vec<u8>, Vec<(u64, Vec<u8>)>) {
    let mut raw = Writer::new();
    raw.len(1);
    raw.u32(0);
    raw.u32(64);
    raw.raw(&[3; 16]);
    let (blob, offset, len, h) = delta(5, raw.as_bytes());
    let mut w = Writer::new();
    w.raw(b"E3RT");
    w.u32(1);
    w.u64(0);
    w.u64(4);
    w.u64(5);
    w.u64(9);
    w.u64(7);
    w.u32(60);
    w.u64(CHANCE_ID);
    w.u8(0);
    w.u64(3);
    w.u64(2);
    w.u32(64);
    w.u32(64);
    w.u64(11);
    for n in [gens, alive] {
        w.len(n);
        for _ in 0..n {
            w.u32(0);
            w.u32(64);
            w.u64(5);
            w.u32(offset);
            w.u32(len);
            w.u64(h);
        }
    }
    w.len(cols);
    for i in 0..cols {
        w.u64(i as u64 + 1);
        w.u8(0);
        w.len(0);
    }
    w.len(absent + usize::from(content) + usize::from(empty));
    for i in 0..absent {
        w.u64(i as u64 + 1);
        w.u8(1);
        w.u8(0);
    }
    if content {
        w.u64(absent as u64 + 1);
        w.u8(0);
        w.u64(0x1234);
    }
    let (none, none_offset, none_len, none_hash) = delta(6, b"");
    if empty {
        w.u64(absent as u64 + 2);
        w.u8(2);
        w.u8(0);
        w.u64(6);
        w.u32(none_offset);
        w.u32(none_len);
        w.u64(none_hash);
    }
    w.bytes(b"args");
    w.bool(content);
    if content {
        w.bytes(b"supplied");
    }
    for _ in 0..3 {
        w.bytes(b"");
    }
    w.u64(0);
    w.len(caps);
    for _ in 0..caps {
        w.str("");
        w.bytes(b"");
    }
    let mut b = w.into_bytes();
    seal(&mut b);
    let mut blobs = if gens + alive > 0 { vec![(5, blob)] } else { Vec::new() };
    if empty {
        blobs.push((6, none));
    }
    (b, blobs)
}

fn shape(w: &mut Writer, x: u32, tag: u8) {
    for i in 0..(if x % 37 == 0 { x % 67 } else { x % 5 }) {
        w.u8(if i % 2 == 0 { 12 } else { 14 });
    }
    w.u8(if x % 5 == 0 { tag } else { (x % 11) as u8 });
}
/// The structured save of oracle/generated.rs before its damage step.
fn written(x: u32, tag: u8, sections: [&[u8]; 2]) -> Vec<u8> {
    let mut w = Writer::new();
    w.raw(b"EXACT3GS");
    w.u32(5);
    w.u64(x.into());
    w.u64(21);
    w.u32(60);
    w.u64(CHANCE_ID);
    shape(&mut w, x, tag);
    w.len(1);
    w.u64(7);
    w.u8(0);
    w.u8(3);
    w.len(2);
    for id in [5, 9] {
        w.u64(id);
        if x % 3 == 0 {
            w.u8(1);
            w.u64(11)
        } else {
            w.u8(0);
            w.u8(3)
        }
    }
    w.u64(x.into());
    w.u64(73);
    w.bytes(b"args");
    if x % 3 == 0 {
        w.bytes(b"supplied")
    }
    w.bytes(b"alloc");
    w.bytes(&[tag; 128][..(x % 129) as usize]);
    w.bytes(sections[0]);
    w.bytes(sections[1]);
    w.bytes(&x.to_le_bytes());
    w.bytes(b"");
    w.bytes(b"\0\n");
    w.u64(x.into());
    // Three capabilities when x % 8 is 5 (the third repeats the second) or
    // 6 (all distinct), so the duplicate scan steps past an earlier name.
    let third = match x % 8 {
        5 => Some("b"),
        6 => Some("c"),
        _ => None,
    };
    w.len(2 + usize::from(third.is_some()));
    w.str("a");
    w.bytes(b"");
    match x % 8 {
        1 => w.str("a"),
        3 => w.str("ß\0"),
        _ => w.str("b"),
    }
    w.bytes(b"payload");
    if let Some(name) = third {
        w.str(name);
        w.bytes(b"more");
    }
    w.into_bytes()
}

fn main() {
    let mut out = String::from("// Generated by oracle/corpus.rs from the unmodified Rust. Do not edit.\n");
    let mut total = 0;

    // Two commits of a 64-row world: the incremental root references both deltas.
    let id = Identity {
        logic: 0x51,
        content: 1,
    };
    let mut sim = Sim::new::<G<64>>(140, 13, id).unwrap();
    let mut s = FaultStore::default();
    let mut t = AutosaveTracker::new("x").unwrap();
    t.commit(&mut s, t.capture_delta(&sim)).unwrap();
    sim.step(1);
    t.commit(&mut s, t.capture_delta(&sim)).unwrap();
    let root = s.get("x-r-b").unwrap().unwrap();
    let blobs: Vec<(u64, Vec<u8>)> = (1..=2)
        .map(|a| (a, s.get(&format!("x-d-{a:016x}")).unwrap().unwrap()))
        .collect();
    assert_eq!(assemble_autosave(&s, "x").unwrap(), sim.save());
    total += root_base("GC_AR_CORPUS_R64", &root, &blobs, &mut out);
    total += save_base("GC_AR_CORPUS_S64", &sim.save(), &mut out);

    // One baseline commit of a 512-row world over two pages.
    let mut sim = Sim::new::<G<512>>(520, 3, id).unwrap();
    let mut s = FaultStore::default();
    let mut t = AutosaveTracker::new("x").unwrap();
    t.commit(&mut s, t.capture_delta(&sim)).unwrap();
    sim.step(1);
    let root = s.get("x-r-a").unwrap().unwrap();
    let blobs = vec![(1, s.get("x-d-0000000000000001").unwrap().unwrap())];
    total += root_base("GC_AR_CORPUS_R512", &root, &blobs, &mut out);

    // Each count at or past the largest value its minimum entry size admits
    // for the bytes after it, so that a larger minimum refuses a root Rust
    // accepts. Sixty span entries outnumber the bytes that follow them.
    for (name, args) in [
        ("GC_AR_CORPUS_GENS", (60, 0, 0, 0, false, false, 0)),
        ("GC_AR_CORPUS_ALIVE", (0, 60, 0, 0, false, false, 0)),
        ("GC_AR_CORPUS_COLS", (0, 0, 34, 0, false, false, 0)),
        ("GC_AR_CORPUS_RES", (0, 0, 0, 30, true, false, 2)),
        ("GC_AR_CORPUS_CAPS", (0, 0, 1, 0, false, false, 3)),
        // The last resource is present and its stored bytes are empty.
        ("GC_AR_CORPUS_EMPTY", (0, 0, 1, 1, false, true, 0)),
    ] {
        let (root, blobs) = built(args.0, args.1, args.2, args.3, args.4, args.5, args.6);
        total += root_base(name, &root, &blobs, &mut out);
    }

    // Structured saves: supplied content args with a non-ASCII capability,
    // plain args, a duplicate capability name, and three capabilities with
    // the third repeating the second or all distinct.
    let pick = |want: &dyn Fn(u32, &Result<Vec<u8>, LoadError>) -> bool| {
        (1..).find(|&x| want(x, &compact_save(&written(x, 7, [b"", b""])))).unwrap()
    };
    let sc = pick(&|x, r| x % 3 == 0 && x % 8 == 3 && x % 5 != 0 && r.is_ok());
    let sp = pick(&|x, r| x % 3 != 0 && x % 8 == 2 && x % 5 == 0 && r.is_ok());
    let sd = pick(&|x, r| {
        x % 8 == 1 && matches!(r, Err(LoadError::DuplicateCapability { .. }))
    });
    let s3d = pick(&|x, r| {
        x % 8 == 5 && matches!(r, Err(LoadError::DuplicateCapability { .. }))
    });
    let s3u = pick(&|x, r| x % 8 == 6 && r.is_ok());
    for (name, x) in [
        ("GC_AR_CORPUS_SC", sc),
        ("GC_AR_CORPUS_SP", sp),
        ("GC_AR_CORPUS_SD", sd),
        ("GC_AR_CORPUS_S3D", s3d),
        ("GC_AR_CORPUS_S3U", s3u),
    ] {
        eprintln!("{name} x={x}");
        total += save_base(name, &written(x, 7, [b"", b""]), &mut out);
    }
    // Both content resources hold bytes: the first one is reported.
    let both = written(sc, 7, [b"bad", b"worse"]);
    assert!(matches!(compact_save(&both), Err(LoadError::ContentSection { id: 5 })));
    total += save_base("GC_AR_CORPUS_SX", &both, &mut out);
    // Ten attempts referenced out of order, a compressible resource and a
    // resource of no bytes.
    let mut sim = Sim::new::<many::H>(640, 5, id).unwrap();
    let mut s = FaultStore::default();
    let mut t = AutosaveTracker::new("x").unwrap();
    t.commit(&mut s, t.capture_delta(&sim)).unwrap();
    for _ in 0..9 {
        sim.step(1);
        t.commit(&mut s, t.capture_delta(&sim)).unwrap();
    }
    let names = s.names().unwrap();
    // The newest root has the larger generation, the word at byte 16.
    let generation = |r: &[u8]| u64::from_le_bytes(r[16..24].try_into().unwrap());
    let (ra, rb) = (s.get("x-r-a").unwrap().unwrap(), s.get("x-r-b").unwrap().unwrap());
    let root = if generation(&rb) >= generation(&ra) { rb } else { ra };
    assert_eq!(assemble_autosave(&s, "x").unwrap(), sim.save());
    let blobs: Vec<(u64, Vec<u8>)> = names
        .iter()
        .filter_map(|n| n.strip_prefix("x-d-"))
        .map(|a| (u64::from_str_radix(a, 16).unwrap(), s.get(&format!("x-d-{a}")).unwrap().unwrap()))
        .collect();
    eprintln!("GC_AR_CORPUS_MANY attempts {}", blobs.len());
    total += root_base("GC_AR_CORPUS_MANY", &root, &blobs, &mut out);
    eprintln!("corpus {total}");
    print!("{out}");
}
