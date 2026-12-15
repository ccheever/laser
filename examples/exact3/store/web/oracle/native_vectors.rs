include!("worker_vectors.rs");
include!("extent_vectors.rs");
use crate::space::{case, Fixture};
use exact_store_files::Refusal as DiskError;

impl RunFiles for Fixture {
    fn layout(&self) -> Option<Layout> {
        Some(Layout::default())
    }
    fn publish_layout(&mut self, _: &Layout, slot: u32) -> Result<(), DiskError> {
        self.trace.borrow_mut().push(210+slot as u8);
        if self.fail.get()==8{return Err(DiskError::NoSpace)}
        Ok(())
    }
    fn stage_runs(&mut self, wanted: &[(u32, bool)]) -> Result<Vec<u64>, DiskError> {
        match self.fail.get() {
            4 => Err(DiskError::NoSpace),
            5 => Err(DiskError::Host("failed staging".into())),
            _ => Ok(wanted
                .iter()
                .map(|&(n, v)| u64::from(n) * 100 + u64::from(v))
                .collect()),
        }
    }
    fn reserve_runs(&mut self, wanted: &[(u32, u64)]) -> Result<(), DiskError> {
        self.trace.borrow_mut().push(250);
        *self.ends.borrow_mut()=wanted.to_vec();
        if self.fail.get()==9{return Err(DiskError::NoSpace)}
        Ok(())
    }
    fn run_extent(&mut self, file: u32) -> Result<(u64, u64), DiskError> {
        let length = self.len(file)?;
        Ok((length, self.allocated.get().unwrap_or(length)))
    }
    fn check_run(&mut self, _: u32) -> Result<(), DiskError> {
        Ok(())
    }
    fn read_into(
        &mut self,
        file: u32,
        mut at: u64,
        outs: &mut [&mut [u8]],
    ) -> Result<(), DiskError> {
        self.scatters.borrow_mut().push(outs.len());
        match self.fail.get() {
            6 => return Err(DiskError::ShortRead),
            7 => return Err(DiskError::Host("scatter refused".into())),
            _ => {}
        }
        let bytes = self.bytes.borrow();
        let data = bytes.get(&file).ok_or(DiskError::NotFound)?;
        for out in outs {
            let end = at as usize + out.len();
            out.copy_from_slice(data.get(at as usize..end).ok_or(DiskError::ShortRead)?);
            at = end as u64;
        }
        Ok(())
    }
    fn advise(&mut self, extents: &[(u32, u64, u64)]) -> Result<(), DiskError> {
        self.advice.borrow_mut().push(extents.len());
        Ok(())
    }
}
fn example() -> Native<Fixture> {
    use exact_store_api::StoreDirectory;
    let store = crate::WebDirectory::new(Fixture::new())
        .open(std::path::Path::new(""), 1)
        .unwrap();
    Native::new(store, Config::default()).unwrap()
}
fn describe(job: Option<crate::maintenance::Job>) -> [u32; 3] {
    job.map_or([0; 3], |j| {
        [if j.frozen { 2 } else { 1 }, j.from as u32, j.to as u32]
    })
}
pub(crate) fn capture() {
    worker_vectors();
    extent_vectors();
    spare::cases();
    write::cases();
    spare::registrations();
    budget::cases();
    remaining();
    read::cases();
    blocks::cases();
    values::cases();
    list::cases();
    clean::cases();
    clean::page_cases();
    clean::turns();
    hold::cases();
    hold::steps();
    hold::reservations();
    relocate::cases();
    walk::cases();
    slice::cases();
    let mut store = example();
    let mut random = 0xf00dcafeu64;
    let mut next = || {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        random >> 32
    };
    for i in 0..105 {
        let n = if i >= 96 {
            if i == 101 {
                3
            } else {
                2
            }
        } else {
            i % 7
        };
        let opt = &mut store.store.options;
        opt.level_bytes = if i == 90 { u64::MAX } else { 1024 };
        opt.level_ratio = std::num::NonZeroU64::new(if i == 89 { u64::MAX } else { 8 }).unwrap();
        opt.level_deletes = 7;
        opt.level_deletes_share = std::num::NonZeroU64::new(4).unwrap();
        opt.list_runs = if i % 3 == 0 { 4 } else { 6 };
        let p = store.parts.as_mut().unwrap();
        p.list.clear();
        let mut records = vec![];
        for j in 0..n {
            let bytes = if i % 5 == 0 {
                300
            } else {
                [300, 1023, 1024, 8192, 9000, 524289, 3145728][next() as usize % 7]
            };
            let values = if i % 4 == 0 { next() % 20000 } else { 0 };
            let rows = 1 + next() % 50;
            let deletes = if i % 5 == 0 { 0 } else { next() % rows };
            let adjacent = if i % 5 == 0 { 0 } else { next() % 10 };
            let (bytes, values, rows, deletes, adjacent) = match (i, j) {
                (96, 0) => (100, 0, 9, 1, 7),
                (96, 1) => (1024, 0, 100, 0, 0),
                (97, 0) => (100, 0, 9, 2, 8),
                (97, 1) => (1024, 0, 10, 0, 0),
                (98, 0) => (100, 0, 8, 7, 0),
                (98, 1) => (100, 3000, 10, 0, 0),
                (99, 0) => (100, 0, 10, 6, 0),
                (99, 1) => (1500, 0, 8, 0, 0),
                (100, 0) => (100, 0, 25, 9, 0),
                (100, 1) => (200, 0, 30, 0, 0),
                (101, _) => (200, 0, 20, 0, 0),
                (102, 0) => (500, 0, 20, 7, 0),
                (102, 1) => (1300, 0, 20, 0, 0),
                (103, 0) => (500, 0, 20, 1, 0),
                (103, 1) => (1300, 1024, 1, 0, 0),
                (104, 0) => (500, 0, 20, 1, 0),
                (104, 1) => (1300, 1025, 1, 0, 0),
                _ => (bytes, values, rows, deletes, adjacent),
            };
            records.extend([bytes, values, rows, deletes, adjacent]);
            p.list.push(Run {
                held: RefCell::new(None),
                root: Ref {
                    file: j as u32,
                    offset: 64,
                    checksum: 0,
                },
                sums: Sums {
                    bytes,
                    values,
                    rows,
                    deletes,
                    ..Default::default()
                },
                adjacent: Cell::new(adjacent),
            });
        }
        let active = if i >= 96 {
            0
        } else if n >= 2 && i % 8 == 0 {
            1
        } else if n >= 2 && i % 8 == 1 {
            2
        } else {
            0
        };
        p.merging = (active != 0).then(|| slice::held(active == 2, 0, 2));
        let m = describe(p.merge_job(opt));
        let stream = p.stream(crate::maintenance::Job {
            frozen: i % 2 == 0,
            from: 0,
            to: i % 3,
        });
        let f = describe(p.flush_job(opt));
        case("nativejobs", i);
        println!(
            "\tif sw_stream(frozen: {}, start: 0, end: {}, count: {n})!={stream}: return false",
            i % 2 == 0,
            i % 3
        );
        println!("\tvar r: FixedArray[u64,35]=fixed_new()\n\tvar options: FixedArray[u64,6]=fixed_new()\n\tvar jobs: FixedArray[u32,6]=fixed_new()");
        for (k, v) in records.iter().enumerate() {
            println!("\tr[{k}]={v}");
        }
        for (k, v) in [
            opt.level_bytes,
            opt.level_ratio.get(),
            7,
            4,
            opt.list_runs as u64,
            0,
        ]
        .into_iter()
        .enumerate()
        {
            println!("\toptions[{k}]={v}");
        }
        println!("\tlet data=r.as_slice().take({})", records.len());
        println!("\tif not sw_native_jobs(runs: data, opt: options.as_slice(), active: {active}, start: 0, end: 2, edit jobs: jobs.as_mut_slice()): return false");
        for (k, v) in m.into_iter().chain(f).enumerate() {
            println!("\tif jobs[{k}]!={v}: return false");
        }
        for (k, run) in p.list.iter().enumerate() {
            println!("\tif sw_native_level(bytes: r[{}], values: r[{}], first: options[0], ratio: options[1], plain: false)!={}: return false",k*5,k*5+1,p.level(run,opt));
        }
        let source = if m[0] == 1 { 1 } else { 0 };
        println!("\tif sw_native_work(merge: jobs[0]==1, moving: false, binds: false, values: false, cleaning: false)!={source}: return false");
        let stop = p.stop();
        let (bytes, calls, full) = store.rewrite_work();
        println!(
            "\tif sw_native_full(available: true, rows: {n}, limit: {})!={full}: return false",
            store.store.options.list_runs
        );
        println!("\tif sw_native_merge_bytes(runs: data, start: jobs[1], end: jobs[2], done: 0, count: 0, pinned: false)!={bytes}: return false");
        println!("\treturn sw_native_calls(bytes: {bytes}, stop: {stop}, advanced: 0)=={calls}");
    }
    budgets();
}
fn budgets() {
    let mut store = example();
    let p = store.parts.as_mut().unwrap();
    let mut files = Fixture::new();
    let mut data = super::run_header(0, 123, false);
    data.resize(2 << 20, 3);
    files.bytes.borrow_mut().insert(9, data);
    p.files.insert(9, RunFile::stated(9, 123, 2 << 20, 0));
    let mut i = 0;
    for checked in [true, false] {
        for (length, have) in [
            (0, 0),
            (1, 0),
            (512, 0),
            (524224, 0),
            (524288, 0),
            (524289, 0),
            (800000, 0),
            (800000, 300000),
        ] {
            for used in [0, 64, 1000, 524224, 524287, 524288, 800000] {
                p.checked.borrow_mut().clear();
                if checked {
                    p.checked.borrow_mut().insert(9);
                }
                p.read.set(100);
                p.read_stalled.set(true);
                p.start_reading();
                let start = p.call_from;
                let stalled = u64::from(p.read_stalled.get());
                p.read.set(100 + used);
                let header = p.header_read(9);
                let room = p.read_room();
                let before = p.admits_read(length);
                p.read_stalled.set(false);
                let mut bytes = vec![0; have];
                let ok = p
                    .read_chunk(&mut files, (9, 64, length), &mut bytes, false)
                    .unwrap();
                let held = p.read_stalled.get();
                let n = bytes.len();
                let code = if ok {
                    2
                } else if n > have {
                    1
                } else {
                    0
                };
                let admit = p.admits_read(length);
                case("readbudget", i);
                i += 1;
                println!(
                    "\tvar meter: FixedArray[u64,3]=fixed_new()\n\tmeter[0]=100\n\tmeter[2]=1"
                );
                println!("\tif not sw_read_begin(edit meter: meter.as_mut_slice()) or meter[1]!={start} or meter[2]!={stalled}: return false");
                println!("\tvar plan: FixedArray[u64,3]=fixed_new()\n\tlet room=sw_read_room(read: {}, start: 100, whole: false)",100+used);
                println!("\tif room!={room} or sw_header_read(checked: {checked})!={header} or sw_read_admit(bytes: {length}, room:)!={before}: return false");
                println!("\tlet code=sw_read_chunk(offset: 64, length: {length}, have: {have}, room:, header: {header}, edit plan: plan.as_mut_slice())");
                println!("\tif code!={code} or (code!=2)!={held}: return false");
                println!("\tmeter[0]+={used}\n\tif code!=0: meter[0]+={header}");
                println!("\tif sw_read_complete(edit meter: meter.as_mut_slice(), count: plan[1], complete: code==2)!={ok} or (meter[2]!=0)!={held}: return false");
                println!("\tlet consumed=meter[0]");
                println!("\tif consumed!={} or sw_read_admit(bytes: {length}, room: sw_read_room(read: consumed, start: 100, whole: false))!={admit}: return false",p.read.get());
                if code != 0 {
                    println!(
                        "\treturn plan[0]=={} and plan[1]=={} and plan[2]=={n}",
                        64 + have,
                        n - have
                    );
                } else {
                    println!("\treturn true");
                }
            }
        }
    }
}

fn remaining() {
    let mut store = example();
    let mut i = 0;
    for bytes in [1, 17, 524288, 12345679, u64::MAX - 1000] {
        for (done, n) in [(0, 0), (0, 1), (1, 1), (1, 3), (2, 3), (7, 13), (13, 17)] {
            let p = store.parts.as_mut().unwrap();
            let parts: Vec<_> = (0..n)
                .map(|k| Part {
                    last: vec![if k < done { 9 } else { 10 }],
                    ..Default::default()
                })
                .collect();
            p.list.clear();
            for j in 0..2 {
                p.list.push(Run {
                    held: RefCell::new((j == 1).then(|| Rc::new(parts.clone()))),
                    root: Ref {
                        file: j,
                        offset: 64,
                        checksum: 0,
                    },
                    sums: Sums {
                        bytes: if j == 0 { 9 } else { bytes },
                        rows: 1,
                        ..Default::default()
                    },
                    adjacent: Cell::new(0),
                });
            }
            p.merging = Some(slice::held(false, 0, 2));
            let (left, calls, _) = store.rewrite_work();
            case("remaining", i);
            i += 1;
            println!("\tvar r: FixedArray[u64,10]=fixed_new()\n\tr[0]=9\n\tr[5]={bytes}");
            println!("\tlet left=sw_native_merge_bytes(runs: r.as_slice(), start: 0, end: 2, done: {done}, count: {n}, pinned: true)");
            println!("\treturn left=={left} and sw_native_calls(bytes: left, stop: {}, advanced: 0)=={calls}",store.parts.as_ref().unwrap().stop());
        }
    }
}
