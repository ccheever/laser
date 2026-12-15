use super::state::hash;
use exact_layout::*;
fn u(n: i32) -> LayoutUnit {
    LayoutUnit::from_raw(n)
}

pub fn children() {
    // All distinct child payloads observed at construction or mutation.
    // Keep length prefixes and order in the Rust hash, including short tails.
    let items = std::fs::read_to_string("placed")
        .unwrap()
        .lines()
        .map(|line| {
            let mut words = line.split_whitespace().map(|s| s.parse::<u32>().unwrap());
            PlacedChild {
                offset: LayoutPoint {
                    x: u(words.next().unwrap() as i32),
                    y: u(words.next().unwrap() as i32),
                },
                fragment: FragmentId(words.next().unwrap()),
            }
        })
        .collect::<Vec<_>>();
    let mut groups = Vec::new();
    for group in items.chunks(65) {
        let list = ChildList::from(group.to_vec());
        groups.extend((group.len() as u32).to_le_bytes());
        for v in group {
            groups.extend(v.offset.x.raw().to_le_bytes());
            groups.extend(v.offset.y.raw().to_le_bytes());
            groups.extend(v.fragment.0.to_le_bytes());
        }
        groups.extend(hash(&list).to_le_bytes());
    }
    std::fs::write("groups", groups).unwrap();
    let mut trace = Vec::<u64>::new();
    for n in [0usize, 1, 3, 4, 5, 6, 31, 32, 33, 39, 63, 64, 65, 66] {
        let arena = FragmentArena::default();
        let other = FragmentArena::default();
        let ids = [
            arena.insert(Fragment::default()),
            arena.insert(Fragment::default()),
        ];
        assert_eq!(
            ids,
            [
                other.insert(Fragment::default()),
                other.insert(Fragment::default())
            ]
        );
        let mut list = ChildList::with_hint(100_000);
        for i in 0..n {
            let item = PlacedChild {
                offset: LayoutPoint {
                    x: u(i as i32),
                    y: u(i32::MAX - i as i32),
                },
                fragment: ids[i % 2],
            };
            if i % 2 == 0 {
                list.push(&arena, item)
            } else {
                arena.retain(item.fragment);
                list.push_retained(&arena, item)
            }
        }
        let base = list.clone();
        let mut copy = base.clone();
        let prefix = n.saturating_sub(1);
        let mut partial = list.clone_prefix(&arena, prefix);
        let replacement = PlacedChild {
            offset: LayoutPoint {
                x: u(-15),
                y: u(i32::MIN),
            },
            fragment: ids[1],
        };
        partial.push(&arena, replacement);
        if n > 0 {
            copy.replace(&arena, 0, *base.get(0).unwrap());
            copy.replace(&arena, n - 1, replacement);
            copy.shift_y_from(&arena, n / 2, u(50));
        }
        let foreign = other.insert(Fragment {
            children: base.clone(),
            ..Default::default()
        });
        let across = other.get(foreign).children.clone();
        trace.extend([
            n as u64,
            hash(&base),
            hash(&copy),
            hash(&partial),
            hash(&across),
            (copy == base) as u64,
        ]);
        for v in [&copy, &partial, &across] {
            let mut mask = 0;
            for j in 0..4 {
                if v.chunk_ptr_eq(&base, j) {
                    mask |= 1 << j;
                }
            }
            trace.push(mask);
        }
        drop((list, base, copy, partial, across));
        for id in ids {
            arena.release(id);
            other.release(id)
        }
        other.release(foreign);
        for a in [&arena, &other] {
            let mut q = a.release_queue();
            let mut count = 0;
            while q.drain(1) > 0 {
                count += 1;
            }
            trace.extend([count, a.fragment_count() as u64]);
        }
    }
    std::fs::write(
        "children",
        trace
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>(),
    )
    .unwrap();
}

// If the last reader disappears between two polls the release cursor
// inherits a directory whose tail could not be popped on the first poll.
pub fn drain() {
    let mut trace = Vec::new();
    for n in [32u32, 33, 64, 65, 96] {
        for before in [0u32, 1, u32::MAX] {
            let a = FragmentArena::default();
            let id = a.insert(Fragment::default());
            let mut list = ChildList::default();
            for _ in 0..n {
                list.push(&a, PlacedChild { fragment: id, offset: LayoutPoint::default() });
            }
            let reader = list.clone();
            drop(list);
            let mut queue = a.release_queue();
            let mut work = queue.drain(before as usize);
            drop(reader);
            while queue.drain(1) != 0 {
                work += 1;
            }
            assert_eq!(a.fragment_count(), 1);
            a.release(id);
            assert!(queue.drain(usize::MAX) > 0);
            assert_eq!(a.fragment_count(), 0);
            for value in [n, before, u32::try_from(work).unwrap()] {
                trace.extend(value.to_le_bytes());
            }
        }
    }
    std::fs::write("drain", trace).unwrap();
}
