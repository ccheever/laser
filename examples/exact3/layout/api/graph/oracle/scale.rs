// Each sample includes all inserts and reads. Removal and validation
// afterwards exercise repeated swap-removal and handle recycling.
use exact_layout::*;
use std::time::Instant;

fn key(index: u32) -> NodeKey {
    NodeKey {
        index,
        generation: 1,
    }
}

fn flags(count: u32) -> u128 {
    let arena = FragmentArena::default();
    let start = Instant::now();
    for i in 0..count {
        arena.set_natural_flag(key(i), 9, 1, i % 2 == 0);
    }
    for i in 0..count {
        assert_eq!(arena.natural_flag(key(i), 9, 1), Some(i % 2 == 0));
    }
    start.elapsed().as_nanos()
}

fn columns(count: u32) -> u128 {
    let arena = FragmentArena::default();
    let ids: Vec<_> = (0..count)
        .map(|i| {
            arena.insert(Fragment {
                node: key(i),
                ..Default::default()
            })
        })
        .collect();
    let start = Instant::now();
    for (i, &content) in ids.iter().enumerate() {
        let node = key(i as u32);
        assert!(arena.set_column_record(
            node,
            Some(ColumnRecord {
                node,
                content,
                column_width: LayoutUnit::from_raw(10),
                block_size: LayoutUnit::from_raw(39),
                columns: vec![],
            })
        ));
    }
    for (i, &id) in ids.iter().enumerate() {
        assert_eq!(arena.column_record(key(i as u32)).unwrap().content, id);
    }
    let elapsed = start.elapsed().as_nanos();
    for parity in [0, 1] {
        for i in (parity..count).step_by(2) {
            assert_eq!(
                arena.column_record(key(i)).unwrap().content,
                ids[i as usize]
            );
            assert!(arena.set_column_record(key(i), None));
            assert!(arena.column_record(key(i)).is_none());
            arena.release(ids[i as usize]);
        }
    }
    let mut q = arena.release_queue();
    while !q.is_empty() {
        q.drain(256);
    }
    assert_eq!(arena.fragment_count(), 0);
    elapsed
}

fn main() {
    for (label, run, first) in [
        ("flags", flags as fn(u32) -> u128, 10_000),
        ("columns", columns, 2_000),
    ] {
        for n in [first, first * 2] {
            let mut times: Vec<_> = (0..9).map(|_| run(n)).collect();
            times.sort_unstable();
            println!("{label},{n},{}", times[4]);
        }
    }
}
