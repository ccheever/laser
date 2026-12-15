include!("directory_vectors.rs");
include!("commit_vectors.rs");
include!("lease_vectors.rs");
include!("read_vectors.rs");
use exact_store_api::{Operation, StoreDirectory};
use std::cell::{Cell, RefCell};
use std::path::Path;

include!(env!("SW_ROOM"));

pub(crate) fn literal(bytes: &[u8]) -> String {
    let mut out = String::from("b\"");
    for b in bytes {
        out.push_str(&format!("\\x{b:02x}"));
    }
    out.push('"');
    out
}

pub(crate) fn case(suite: &str, i: usize) {
    println!("@export_abi\npub fn test_sw_{suite}_{i}() -> bool:\n\tfacets no_gc, fuel");
}

#[derive(Clone, Default)]
pub(crate) struct Fixture {
    pub(crate) ends: Rc<RefCell<Vec<(u32,u64)>>>,
    pub(crate) trace:Rc<RefCell<Vec<u8>>>,
    pub(crate) allocated: Rc<Cell<Option<u64>>>,
    kept: Rc<Cell<u32>>,
    queries: Rc<RefCell<Vec<u32>>>,
    pub(crate) scatters: Rc<RefCell<Vec<usize>>>,
    pub(crate) singles: Rc<RefCell<Vec<u64>>>,
    pub(crate) advice: Rc<RefCell<Vec<usize>>>,
    ops: Rc<RefCell<Vec<u8>>>,
    events: Rc<RefCell<Vec<u8>>>,
    pub(crate) fail: Rc<Cell<u8>>,
    pub(crate) bytes: Rc<RefCell<BTreeMap<u32, Vec<u8>>>>,
    pub(crate) limit: Rc<Cell<Option<u64>>>,
    pub(crate) asked: Rc<Cell<u32>>,
    pub(crate) calls: Rc<RefCell<Vec<u32>>>,
    pub(crate) fault: Rc<Cell<Option<u32>>>,
}
impl FileLayer for Fixture {
    fn len(&mut self, file: u32) -> Result<u64, FileRefusal> {
        if self.fail.get() == 3 {
            return Err(FileRefusal::Host("lost writer".into()));
        }
        self.calls.borrow_mut().push(file);
        if self.fault.get() == Some(file) {
            return Err(FileRefusal::Host("length".into()));
        }
        self.bytes
            .borrow()
            .get(&file)
            .map(|v| v.len() as u64)
            .ok_or(FileRefusal::NotFound)
    }
    fn read(&mut self, file: u32, at: u64, out: &mut [u8]) -> Result<(), FileRefusal> {
        self.singles.borrow_mut().push(at);
        let bytes = self.bytes.borrow();
        let data = bytes.get(&file).ok_or(FileRefusal::NotFound)?;
        out.copy_from_slice(
            data.get(at as usize..at as usize + out.len())
                .ok_or(FileRefusal::ShortRead)?,
        );
        Ok(())
    }
    fn write(&mut self, file: u32, at: u64, b: &[u8]) -> Result<(), FileRefusal> {
        self.trace.borrow_mut().push(if file<2{200+file as u8}else{100+file as u8});
        self.events.borrow_mut().push(1);
        if file <= 1 {
            self.ops.borrow_mut().extend([file as u8, b[16], b[24]]);
        } else {
            self.ops.borrow_mut().extend([
                if at == 0 { 2 } else { 3 },
                file as u8,
                if at == 0 { b.get(16).copied().unwrap_or(0) } else { 0 },
            ]);
        }
        if self.fail.get() == 1 {
            return Err(FileRefusal::NoSpace);
        }
        let mut bytes = self.bytes.borrow_mut();
        let data = bytes.get_mut(&file).ok_or(FileRefusal::NotFound)?;
        let end = at as usize + b.len();
        data.resize(data.len().max(end), 0);
        data[at as usize..end].copy_from_slice(b);
        Ok(())
    }
    fn truncate(&mut self, file: u32, n: u64) -> Result<(), FileRefusal> {
        self.bytes
            .borrow_mut()
            .get_mut(&file)
            .ok_or(FileRefusal::NotFound)?
            .resize(n as usize, 0);
        Ok(())
    }
    fn flush(&mut self, file: u32) -> Result<(), FileRefusal> {
        self.trace.borrow_mut().push(file as u8);
        self.events.borrow_mut().push(2);
        self.ops.borrow_mut().extend([4, file as u8, 0]);
        if self.fail.get() == 2 {
            return Err(FileRefusal::NoSpace);
        }
        Ok(())
    }
}
impl FileInventory for Fixture {
    fn kept(&self, file: u32) -> bool {
        self.queries.borrow_mut().push(file);
        file < 32 && (1 << file) & self.kept.get() != 0
    }
    fn present(&self) -> Vec<u32> {
        self.bytes.borrow().keys().copied().rev().collect()
    }
}
impl Host for Fixture {
    type Files = Self;
    fn files(&self, _: &Path) -> Result<Self, Refusal> {
        Ok(self.clone())
    }
    fn claim_writer(&self, _: &mut Self, _: u64) -> Result<(), Refusal> {
        Ok(())
    }
    fn busy(&self, _: &Path) -> bool {
        false
    }
    fn allowance(&self, _: &Self) -> Option<u64> {
        self.asked.set(self.asked.get() + 1);
        self.limit.get()
    }
}
impl Fixture {
    pub(crate) fn new() -> Self {
        let host = Self::default();
        for n in 0..3 {
            host.bytes.borrow_mut().insert(n, vec![]);
        }
        host
    }
}

fn charges() {
    for (i, (end, held, frozen, data, key, unit)) in [
        (4096, 0, 0, 0, 0, false),
        (4097, 1023, 0, 4092, 1024, true),
        (8190, 345, 1024, 4093, 40, false),
        (8192, 345, 1024, 4091, 40, true),
        (8191, 314, 1024, 1 << 22, 512, true),
        (4095, 123, 128, 9999, 1, false),
        (8184, 0, 0, 1234567, 1024, true),
        (4096, 123, 0, 1234567, 2, false),
    ]
    .into_iter()
    .enumerate()
    {
        let [a, b] = need(end, held + frozen, frozen != 0, data, key, unit);
        case("spacecharge", i);
        println!(
            "\tvar s: FixedArray[u64,3]=fixed_new()\n\tvar charge: FixedArray[u64,2]=fixed_new()"
        );
        println!("\tif not sw_space_hold(edit sums: s.as_mut_slice(), length: {held}, data: {data}, key: {key}): return false");
        println!(
            "\tif sw_run_bound(data: {data}, key: {key})!={}: return false",
            run_bound(data, key)
        );
        println!("\tif not sw_space_need(sums: s.as_slice(), end: {end}, frozen: {frozen}, unit: {unit}, wide: false, edit need: charge.as_mut_slice()): return false");
        println!("\treturn charge[0]=={a} and charge[1]=={b}");
    }
    let mut i = 0;
    for batch in [
        Batch::default(),
        rows(0, 1),
        rows(3, 14),
        Batch::new([Operation::Delete(vec![8; 1024])]).unwrap(),
        Batch::new([
            sized(10, 0),
            Operation::Delete(vec![1; 55]),
            sized(12, 8192),
        ])
        .unwrap(),
    ] {
        for durability in [Durability::Strict, Durability::Relaxed] {
            let r = Reservation::new(&batch, durability);
            let mut input = vec![];
            for (key, value) in batch.entries() {
                input.extend((key.len() as u32).to_le_bytes());
                input.extend(value.map_or(u32::MAX, |v| v.len() as u32).to_le_bytes());
            }
            for start in [4096, 4097, 8184, 8191, u64::MAX - 31, u64::MAX - 32] {
                case("spacerecord", i);
                i += 1;
                let end = r.end(start);
                println!("\treturn sw_test_charge(entries: {}, strict: {}, record: {}, puts: {}, key: {}, start: {start}, code: {}, want: {})",literal(&input),r.strict,r.record,r.puts,r.max_key,if end.is_err(){6}else{0},end.unwrap_or(0));
            }
        }
    }
}

fn map_cases() {
    for (i, seq) in [
        vec![0, 7, 3, 1, 2, 6, 5, 4, 0, 3, 7, 1, 5, 2, 4, 6],
        vec![
            u32::MAX,
            0,
            1 << 31,
            (1 << 31) + 1,
            17,
            1,
            u32::MAX,
            1,
            17,
            0,
        ],
        vec![18, 2, 3, 4, 3, 18, 0, 32, 1, 2, 4, 19, 32, 1, 0, 19],
        vec![1, 22, 123, 25, 11, 0, 10, 1, 22, 123, 0, 10],
    ]
    .into_iter()
    .enumerate()
    {
        let mut files = Fixture::new();
        files.limit.set(Some(71680));
        let host = Rc::new(files.clone());
        let mut q = Quota::open(&mut files, &host, &[]).unwrap();
        let mut actions = vec![];
        let mut answers = vec![];
        for (j, id) in seq.into_iter().enumerate() {
            let forget = q.retired.contains_key(&id);
            let bytes = if i == 3 && j == 1 {
                u64::MAX
            } else {
                j as u64 + 1
            };
            if forget {
                q.forget_removed(id);
            } else {
                q.retire(id, bytes);
            }
            actions.extend(id.to_le_bytes());
            actions.extend(bytes.to_le_bytes());
            actions.push(forget as u8);
            answers.extend(q.retired_bytes.to_le_bytes());
            answers.push(q.retired.len() as u8);
            for (file, size) in &q.retired {
                answers.extend(file.to_le_bytes());
                answers.extend(size.to_le_bytes());
            }
        }
        case("spacemap", i);
        println!(
            "\treturn sw_test_map(ops: {}, want: {})",
            literal(&actions),
            literal(&answers)
        );
    }
}

fn measured() {
    for i in 0..9 {
        let mut files = Fixture::new();
        let host = Rc::new(files.clone());
        let mut q = Quota::open(&mut files, &host, &[]).unwrap();
        for (n, size) in [(12, 10), (0, 17), (25, 40), (u32::MAX, 33)] {
            files.bytes.borrow_mut().insert(n, vec![42; size]);
        }
        let finished = [25, 12, 65, 0, 12, u32::MAX];
        files.limit.set(Some(16400));
        if i < 6 {
            files.fault.set(Some(finished[i]));
        }
        let mut refresh = false;
        if i >= 7 {
            q.read(&mut files, &finished).unwrap();
            files.calls.borrow_mut().clear();
            files.bytes.borrow_mut().remove(&12);
            files.bytes.borrow_mut().get_mut(&25).unwrap().resize(90, 1);
            if i == 8 {
                files.fault.set(Some(25));
            }
            refresh = true;
        }
        let result = if refresh {
            q.refresh(&mut files)
        } else {
            q.read(&mut files, &finished)
        };
        let mut log = vec![];
        for id in files.calls.borrow().iter() {
            let n = if files.fault.get() == Some(*id) {
                u32::MAX - 1
            } else {
                files
                    .bytes
                    .borrow()
                    .get(id)
                    .map_or(u32::MAX, |v| v.len() as u32)
            };
            log.extend(id.to_le_bytes());
            log.extend(n.to_le_bytes());
        }
        case("spaceread", i);
        println!("\treturn sw_test_quota(trace: {}, refresh: {refresh}, failed: {}, counted: {}, allowance: {}, n: {}, bytes: {})",literal(&log),result.is_err(),q.counted,q.allowance.unwrap_or(0),q.retired.len(),q.retired_bytes);
    }
}

pub fn vectors() {
    crate::maintenance::maint_vectors();
    crate::maintenance::rewrite_vectors();
    crate::maintenance::seal_vectors();
    crate::maintenance::turn_vectors();
    directory_vectors();
    crate::native::runs::capture();
    append_vectors();
    commit_vectors();
    lease_vectors();
    read_vectors();
    heap_vectors();
    bound_vectors();
    inventories();
    policy_cases();
    triggers();
    decisions();
    totals();
    charges();
    map_cases();
    measured();
}

fn decisions() {
    for (i, (initial, new_limit, retired, actual, log, asked)) in [
        (80_000, 20_000, 0, 0, 4096, false),
        (20_000, 80_000, 0, 0, 4096, false),
        (20_000, 80_000, 0, 0, 4096, true),
        (20_000, 20_000, 0, 0, 4096, false),
        (16_000, 80_000, 0, 0, 4096, false),
        (16_000, 80_000, 0, 0, 4096, true),
        (16_000, 16_000, 0, 0, 4096, false),
        (9_000, 9_000, 0, 0, 8192, false),
        (10_000, 10_000, 0, 0, 8192, false),
        (24_000, 24_000, 25_000, 0, 4096, false),
        (24_000, 24_000, 25_000, 12_345, 4096, true),
        (10_000, 0, 0, 0, 8192, false),
        (9_284, 9_284, 0, 0, 8192, false),
        (9_283, 9_283, 0, 0, 8192, false),
        (0, 0, 0, 0, 4096, false),
    ]
    .into_iter()
    .enumerate()
    {
        let files = Fixture::new();
        let directory = crate::WebDirectory::new(files.clone());
        let mut store = directory.open(Path::new(""), 1).unwrap();
        files.limit.set((initial != 0).then_some(initial));
        store.ask_allowance().unwrap();
        if retired != 0 {
            store.quota.retire(8, retired);
            if actual != 0 {
                files.bytes.borrow_mut().insert(8, vec![42; actual]);
            }
        }
        store.log.end = log;
        files.limit.set((new_limit != 0).then_some(new_limit));
        files.calls.borrow_mut().clear();
        files.asked.set(0);
        let batch = rows(0, 1);
        let r = store.reservation(&batch, Durability::Strict);
        let charge = r
            .map(|r| store.charge(r.end(log).unwrap(), r.puts, r.max_key, true))
            .unwrap_or_default();
        let hold = store.holds(8192);
        let waits = store.awaits_removal(charge[0]);
        let mut already = asked;
        let result = store.reserve(r, &mut already);
        let code = match result {
            Ok(()) => 0,
            Err(Refusal::Busy) => 5,
            Err(Refusal::Full) => 6,
            e => panic!("{e:?}"),
        };
        case("spaceadmit", i);
        println!("\treturn sw_test_admit(initial: {initial}, newer: {new_limit}, retired: {retired}, actual: {actual}, log: {log}, asked: {asked}, now: {}, later: {}, holds: {hold}, waits: {waits}, code: {code}, calls: {}, probes: {}, after: {already}, pressure: {})",charge[0],charge[1],files.asked.get(),files.calls.borrow().len(),store.pressed);
    }
}

fn totals() {
    for (i, ids) in [vec![1, 0, 12, 65], vec![25, 12, 0, 25, u32::MAX], vec![]]
        .into_iter()
        .enumerate()
    {
        let files = Fixture::new();
        let directory = crate::WebDirectory::new(files.clone());
        let mut store = directory.open(Path::new(""), 1).unwrap();
        files.bytes.borrow_mut().insert(12, vec![1; 9]);
        files.bytes.borrow_mut().insert(25, vec![1; 17]);
        files.bytes.borrow_mut().insert(u32::MAX, vec![1; 81]);
        store.requests.finished = ids;
        files.calls.borrow_mut().clear();
        let answer = store.file_space().unwrap();
        let mut trace = vec![];
        for file in files.calls.borrow().iter() {
            let n = files
                .bytes
                .borrow()
                .get(file)
                .map_or(u32::MAX, |v| v.len() as u32);
            trace.extend(n.to_le_bytes());
            trace.push(store.requests.finished.contains(file) as u8);
        }
        case("spacetotal", i);
        println!(
            "\treturn sw_test_space_total(trace: {}, disk: {}, reclaim: {})",
            literal(&trace),
            answer.disk,
            answer.reclaimable
        );
    }
}

fn encode(job: Option<crate::Job>) -> u32 {
    job.map_or(u32::MAX, |j| j.from as u32 * 8 + j.to as u32)
}

fn policy_cases() {
    use crate::{run, Job, Rewrite};
    let mut random = 0x5eed_u32;
    let mut draw = || {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        random
    };
    for i in 0..98 {
        let files = Fixture::new();
        let directory = crate::WebDirectory::new(files.clone());
        let mut store = directory.open(Path::new(""), 1).unwrap();
        let o = &mut store.options;
        o.level_bytes = 1000;
        o.level_ratio = std::num::NonZeroU64::new(4).unwrap();
        o.level_deletes = 4;
        o.level_deletes_share = std::num::NonZeroU64::new(3).unwrap();
        o.list_runs = 4 + i % 3;
        let n = if i == 96 {
            3
        } else if i == 97 {
            2
        } else if i < 8 {
            i % 5
        } else if i < 36 {
            o.list_runs
        } else {
            draw() as usize % (o.list_runs + 1)
        };
        for j in 0..n {
            let length = match i {
                0..=7 => 999,
                97 => [1000, 4000][j],
                8..=12 => {
                    if j == 0 {
                        999
                    } else {
                        1000
                    }
                }
                13..=16 => 4000,
                17..=20 => {
                    if j <= 1 {
                        999
                    } else {
                        4000
                    }
                }
                _ => [700, 999, 1000, 1300, 3999, 4000, 8000][draw() as usize % 7],
            };
            let deletes = if i == 97 {
                [8, 0][j]
            } else if i < 15 {
                0
            } else {
                (draw() % 15) as u64
            };
            let rows = if i == 97 {
                16
            } else if i < 15 {
                100
            } else {
                16 + (draw() % 80) as u64
            };
            let mut tree = run::Tree::default();
            tree.index_at = length - 44;
            let file = run::File {
                number: 10 + j as u32,
                length,
                checksum: 0,
            };
            let r = tree.run(file, (1 + draw() as usize % 200, 1, deletes, rows), 0);
            r.adjacent.set(if i == 97 || deletes == 0 {
                0
            } else {
                draw() as u64 % (deletes + 1)
            });
            store.runs.push(r);
        }
        let held = if i % 7 == 3 && n > 3 { 2 } else { 0 };
        let merging = if i == 96 {
            1
        } else if n > 1 && i % 4 == 0 {
            1 + (i % 8 == 0) as u64
        } else {
            0
        };
        let free = if merging == 0 { n } else { n - 2 };
        if held != 0 {
            store.rewrite = Some(Rewrite::new(
                22,
                4,
                Job {
                    frozen: true,
                    from: 0,
                    to: held,
                },
                [false; 2],
                0,
            ));
        }
        if merging != 0 {
            let mut r = Rewrite::new(
                23,
                3,
                Job {
                    frozen: false,
                    from: free,
                    to: n,
                },
                [false; 2],
                0,
            );
            r.reserve = if merging == 1 { 7200 } else { 0 };
            store.merge = Some(r);
        }
        store.rows.longest = 14;
        store.log.end = if i % 7 == 5 { 4096 } else { 12345 };
        store.frozen_extent = if held == 0 { 0 } else { 16384 };
        store.pressed = i % 5 == 1;
        let owed = i % 7 != 2;
        let now = store.charge(store.log.end, 0, 0, false)[0];
        let limit = if i == 97 {
            None
        } else {
            match i % 5 {
                2 => Some(now),
                3 => Some(now + 10_000),
                4 => Some(now + 100_000),
                _ => None,
            }
        };
        files.limit.set(limit);
        store.ask_allowance().unwrap();
        let (f, m) = crate::maintenance::routes(&store, owed);
        let mut runs = vec![];
        let mut levels = vec![];
        let mut limits = vec![];
        store.share_cache();
        for r in &store.runs {
            for field in [
                r.file.length,
                r.data_bytes(),
                r.max_key as u64,
                r.rows,
                r.deletes,
                r.adjacent.get(),
            ] {
                runs.extend(field.to_le_bytes());
            }
            levels.push(store.level(r));
            limits.extend((run::limit(r) as u64).to_le_bytes());
        }
        let opts = [
            1000u64,
            4,
            4,
            3,
            store.options.list_runs as u64,
            held as u64,
            free as u64,
            merging,
            14,
            store.log.end,
            store.frozen_extent,
            now,
        ];
        let options: Vec<u8> = opts.iter().flat_map(|x| x.to_le_bytes()).collect();
        case("route", i);
        println!("\treturn sw_test_route(rows: {}, options: {}, levels: {}, limits: {}, budget: {}, checksum: {}, allowance: {}, pressed: {}, owed: {owed}, place: {}, flush: {}, merge: {}, routed_flush: {}, routed_merge: {})",literal(&runs),literal(&options),literal(&levels),literal(&limits),store.options.index_cache_bytes,store.read_checksum_bytes(),limit.unwrap_or(0),store.pressed,store.place().map_or(u32::MAX,|p|p as u32),encode(store.flush_job()),encode(store.merge_job()),encode(f),encode(m));
    }
}

fn triggers() {
    let files = Fixture::new();
    let directory = crate::WebDirectory::new(files);
    let mut store = directory.open(Path::new(""), 1).unwrap();
    let o = &mut store.options;
    o.freeze_bytes = 100;
    o.freeze_entries = 8;
    o.freeze_extent = 8192;
    o.replay_bytes = 400;
    o.replay_entries = 24;
    for (i, (end, frozen, records, entries, more_rows, more_bytes, pressed)) in [
        (4096, 0, 0, 0, 100, 1000, false),
        (4097, 0, 1, 1, 23, 399, true),
        (8192, 0, 100, 8, 16, 300, false),
        (8192, 0, 101, 8, 16, 300, false),
        (8192, 0, 100, 9, 16, 300, false),
        (12288, 0, 100, 8, 17, 300, false),
        (12289, 0, 100, 8, 16, 301, false),
        (12288, 16384, 100, 8, 5, 60, false),
        (4097, 8192, 1, 1, 21, 398, false),
    ]
    .into_iter()
    .enumerate()
    {
        store.log.end = end;
        store.log.record_bytes = records;
        store.rows.entries = entries;
        store.frozen_extent = frozen;
        store.frozen_records = if frozen == 0 { 0 } else { 39 };
        store.frozen.entries = if frozen == 0 { 0 } else { 6 };
        store.pressed = pressed;
        let totals = store.replay();
        case("trigger", i);
        println!("\tvar t: FixedArray[u64,2]=fixed_new()\n\tif not sw_replay_totals(records: {records}, held: {}, entries: {entries}, frozen: {}, edit totals: t.as_mut_slice()): return false",store.frozen_records,store.frozen.entries);
        println!(
            "\tif t[0]!={} or t[1]!={}: return false",
            totals.0, totals.1
        );
        println!(
            "\tif sw_uncompacted(live: {end}, frozen: {frozen})!={}: return false",
            store.uncompacted()
        );
        println!("\tif sw_replay_over(held: t[0], count: t[1], bytes: {more_bytes}, entries: {more_rows}, limit: 400, most: 24, extent: false)!={}: return false",store.replay_over((more_bytes,more_rows)));
        println!("\tlet due=sw_freeze_due(end: {end}, records: {records}, entries: {entries}, limit: 100, count: 8, extent: 8192, pressure: 8388608, runs: 0, mode: 0)");
        println!("\treturn due=={} and sw_owes_work(rewrite: false, merge: false, retired: false, freeze: due, pressed: {pressed}, due: false, end: {end}, runs: 0)=={}",store.freeze_due(),store.owes_work());
    }
    for (i, ahead) in [0, 3, u32::MAX - 2, u32::MAX - 1, u32::MAX]
        .into_iter()
        .enumerate()
    {
        let files = crate::maintenance::upcoming(ahead);
        case("upcoming", i);
        println!("\tvar f: FixedArray[u32,2]=fixed_new()\n\tif sw_upcoming(ahead: {ahead}, edit files: f.as_mut_slice())!={}: return false",files.len());
        for (j, id) in files.iter().enumerate() {
            println!("\tif f[{j}]!={id}: return false");
        }
        println!("\treturn true");
    }
}

fn inventories() {
    for i in 0..4 {
        let files = Fixture::new();
        let directory = crate::WebDirectory::new(files.clone());
        let mut store = directory.open(Path::new(""), 1).unwrap();
        store.state.runs[0] = Some(crate::run::File {
            number: 17,
            length: 6,
            checksum: 0,
        });
        store.state.frozen = Some(16);
        store.requests.needed = vec![7, 10, 7];
        store.requests.finished = vec![40, u32::MAX, 25, 40];
        store.retired = Some(Default::default());
        store.retired.as_mut().unwrap()[0] = Some(19);
        for id in [17, 25, 40, 44, u32::MAX] {
            files
                .bytes
                .borrow_mut()
                .insert(id, vec![42; id as usize % 91]);
        }
        if i == 1 {
            files.bytes.borrow_mut().clear();
        }
        if i == 2 {
            store.requests.finished.clear();
            store.state.frozen = None;
        }
        if i == 3 {
            store.requests.finished.extend([1, 0, 2, 7, 10, 17, 19]);
        }
        files.calls.borrow_mut().clear();
        let space = store.file_space().unwrap();
        let mut log = vec![];
        for id in files.calls.borrow().iter() {
            let size = files
                .bytes
                .borrow()
                .get(id)
                .map_or(u32::MAX, |b| b.len() as u32);
            log.extend(id.to_le_bytes());
            log.extend(size.to_le_bytes());
        }
        case("inventory", i);
        println!("\tvar ids: FixedArray[u32,64]=fixed_new()");
        let mut start = 0;
        let mut args = String::new();
        for (name, values) in [
            ("present", files.present()),
            ("runs", vec![17]),
            ("needed", store.requests.needed.clone()),
            ("retired", vec![19]),
            ("finished", store.requests.finished.clone()),
        ] {
            for (j, id) in values.iter().enumerate() {
                println!("\tids[{}]={id}", start + j);
            }
            args += &format!(
                "{name}: ids.as_slice().tail({start}).take({}), ",
                values.len()
            );
            start += values.len();
        }
        println!("\treturn sw_test_inventory({args}live: {}, frozen: {}, has_frozen: {}, trace: {}, disk: {}, reclaim: {})",store.live(),store.state.frozen.unwrap_or(0),store.state.frozen.is_some(),literal(&log),space.disk,space.reclaimable);
    }
}
