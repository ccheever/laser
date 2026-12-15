use super::{emit, store, Place};
use exact_game_store::*;

mod limits {
    include!(concat!(
        env!("LANE_ROOT"),
        "/rust/game/store/tests/common/limits.rs"
    ));
}

// An initial live prefix and a script of attempts. Observe each operation,
// including stale retries, on the unmodified store.
fn run(mut s: Store, n: u32, generation: u32, drop: &[u32], fault: Option<Fault>) {
    let keep = matches!(fault, Some(Fault::KeepGeneration)) as u32;
    let skip = matches!(fault, Some(Fault::UpcomingSkipsFree)) as u32;
    if let Some(f) = fault {
        s.work().inject(f);
    }
    println!("alloc,0,{n},{generation},0,1,0,0,{}", s.len());
    let old = s.at(drop[0]).unwrap();
    for &i in drop {
        let e = s.at(i).unwrap();
        for _ in 0..2 {
            let result = s.despawn(e);
            println!(
                "alloc,1,{i},{},{keep},{},0,0,{}",
                e.generation,
                result as u32,
                s.len()
            );
        }
    }
    for count in [0, 1, u32::MAX, 5] {
        let mut output = Vec::new();
        let ok = s.upcoming(count, &mut output);
        let used = output.iter().filter(|e| e.index < n).count();
        println!(
            "alloc,2,{count},0,{skip},{},{used},{},{}",
            ok as u32,
            output.len() - used,
            s.len()
        );
    }
    for _ in 0..5 {
        let e = s.spawn(());
        println!("alloc,3,0,0,0,1,{},{},{}", e.index, e.generation, s.len());
        for candidate in [e, old] {
            println!(
                "alloc,4,{},{},0,{},0,0,{}",
                candidate.index,
                candidate.generation,
                s.alive(candidate) as u32,
                s.len()
            );
        }
    }
}

fn allocator() {
    let source = include_str!(concat!(
        env!("LANE_ROOT"),
        "/rust/game/store/tests/store.rs"
    ));
    let indices: Vec<u32> = source
        .split_once("fn the_lowest_free_index_is_reused_first()")
        .unwrap()
        .1
        .split_once("for index in [")
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0
        .split(',')
        .map(|s| s.trim().parse().unwrap())
        .collect();
    for fault in [
        None,
        Some(Fault::KeepGeneration),
        Some(Fault::UpcomingSkipsFree),
    ] {
        run(store(64, 200), 200, 0, &indices, fault);
    }
    for rows in [64, 512] {
        run(limits::loaded(rows, &[u32::MAX]), 1, u32::MAX, &[0], None);
    }
    for n in [8, 64] {
        let mut generations = vec![u32::MAX - 1; n];
        generations.push(0);
        run(
            limits::loaded(64, &generations),
            n as u32 + 1,
            u32::MAX - 1,
            &(0..=n as u32).collect::<Vec<_>>(),
            None,
        );
    }
}

fn marks(rows: usize, n: u32, every: bool) {
    let mut s = store(rows, rows as u32);
    if every {
        s.work().inject(Fault::ProbeEveryMark);
    }
    let saved = s.capture();
    s.close_marks();
    let prior = s.revision();
    for i in [63, rows as u32 - 1] {
        s.require_mut::<Place>(s.at(i).unwrap()).0 += 1;
    }
    s.close_marks();
    let start = s.revision();
    for i in 0..n {
        s.require_mut::<Place>(s.at(i).unwrap()).0 += 1;
    }
    s.close_marks();
    let current = s.revision();
    // The order of the revisions, including equality, is the only input to
    // mark comparisons. The script gives each write batch a distinct rank.
    for (rank, since) in [Revision(0), prior, start, current].into_iter().enumerate() {
        if rank == 3 {
            s.restore(&saved);
        }
        s.work().reset();
        let c = &s.columns()[0];
        let (page, words, whole) = c.marked_words(since.0).next().unwrap();
        let probes = s.work().counters().row_marks_probed();
        let (p, span) = c.marked_pages(since.0).next().unwrap();
        assert_eq!((page, p), (0, 0));
        let mut order = 0u64;
        for (row, present) in c.marked(since.0) {
            assert!(present);
            order = order.wrapping_mul(257).wrapping_add(row as u64 + 1);
        }
        let mut fields = vec![
            rows as u64,
            n as u64,
            every as u64,
            rank as u64,
            probes,
            span.start as u64,
            span.end as u64,
            order,
            whole as u64,
        ];
        fields.extend(words);
        emit("marks", &fields);
    }
}

fn visible(rows: usize, skip: bool) {
    let mut s = Store::new(rows, vec![]);
    if skip {
        s.work().inject(Fault::SkipEntityDeaths);
    }
    let first = s.revision();
    let a = s.spawn(());
    let saved = s.capture();
    let record = |s: &Store, since, present: bool, total: usize| {
        let events = s.marked_entities(since).collect::<Vec<_>>();
        let alive = events.iter().filter(|(_, e)| e.is_some()).count();
        println!(
            "visible,{},{},{total},{},{alive}",
            skip as u32,
            present as u32,
            events.len()
        );
    };
    record(&s, first, true, 1);
    let before = s.revision();
    s.despawn(a);
    record(&s, before, false, 1);
    let dead = s.revision();
    s.spawn(());
    for since in [before, dead] {
        record(&s, since, true, 1);
    }
    let restore = s.revision();
    s.restore(&saved);
    record(&s, restore, true, rows);
}

pub fn trace() {
    allocator();
    for rows in [64, 512] {
        for fault in [false, true] {
            visible(rows, fault);
            for n in [1, 16, 17, 64] {
                marks(rows, n, fault);
            }
        }
    }
}
