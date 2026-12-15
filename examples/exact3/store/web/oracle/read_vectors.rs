fn disk(store: &mut WebStore<Fixture>, file: u32, items: &[u8]) {
    use crate::run::{BlockBuilder, File, Tree};
    let mut tree = Tree::default();
    let mut block = BlockBuilder::default();
    let mut deletes = 0;
    for pair in items.chunks_exact(2) {
        if pair[1] == 0 {
            deletes += 1;
        }
        block.push(&pair[..1], (pair[1] != 0).then_some(&pair[1..]), None, None);
    }
    let mut data = crate::format::header(3);
    data.extend(block.finish(16, &mut tree, None).unwrap());
    while let Some(page) = tree.page(data.len() as u64) {
        data.extend(page);
    }
    let n = items.len() as u64 / 2;
    let (footer, checksum) = tree.footer(data.len() as u64, (n, deletes), 1, 1).unwrap();
    data.extend(footer);
    let r = tree.run(
        File {
            number: file,
            length: data.len() as u64,
            checksum,
        },
        (1, 1, deletes, n),
        0,
    );
    store.files.get_mut().bytes.borrow_mut().insert(file, data);
    store.runs.push(r);
}

fn read_vectors() {
    use exact_store_api::{Bound, Range};
    let mut i = 0;
    for (stage, source) in [
        [
            &[3, 31, 4, 0, 6, 60][..],
            &[2, 0, 3, 0, 5, 50],
            &[1, 10, 2, 20, 3, 30, 4, 40],
            &[1, 5, 7, 0, 8, 0],
        ],
        [
            &[4, 41, 7, 71][..],
            &[2, 0, 8, 0],
            &[2, 0, 3, 0, 4, 0, 6, 0, 7, 0, 8, 0],
            &[1, 10, 2, 20, 3, 30, 4, 40, 5, 50, 6, 60, 7, 70, 8, 80],
        ],
    ]
    .into_iter()
    .enumerate()
    {
        let files = Fixture::new();
        let directory = crate::WebDirectory::new(files);
        let mut store = directory.open(Path::new(""), 1).unwrap();
        for (rows, items) in [&mut store.rows, &mut store.frozen].into_iter().zip(source) {
            for pair in items.chunks_exact(2) {
                rows.apply(&pair[..1], (pair[1] != 0).then_some(&pair[1..]));
            }
        }
        disk(&mut store, 12, source[2]);
        disk(&mut store, 13, source[3]);
        let mut data = vec![];
        let mut ends = vec![0];
        for list in source {
            data.extend_from_slice(list);
            ends.push(data.len() as u8);
        }
        let keys = [6, 2, 5, 1, 4, 3, 6, 8, 7, 0];
        let got = store.get_rows(&keys.chunks(1).collect::<Vec<_>>()).unwrap();
        let ans: Vec<_> = got.iter().map(|v| v.as_ref().map_or(0, |x| x[0])).collect();
        case("gather", stage);
        println!(
            "\treturn sw_test_gather(data: {}, ends: {}, keys: {}, want: {})",
            literal(&data),
            literal(&ends),
            literal(&keys),
            literal(&ans)
        );
        for with_disk in [true, false] {
            let runs = (!with_disk).then(|| std::mem::take(&mut store.runs));
            for (j, query) in [keys.as_slice(), &keys[..0], &keys[..1], &keys[2..6]]
                .into_iter()
                .enumerate()
            {
                let input = query.chunks(1).collect::<Vec<_>>();
                let rows = store.get_rows(&input).unwrap();
                for (&key, ans) in input.iter().zip(&rows) {
                    assert_eq!(&store.get_row(key).unwrap(), ans);
                }
                let ans: Vec<_> = rows
                    .iter()
                    .map(|v| v.as_ref().map_or(0, |x| x[0]))
                    .collect();
                case("pointbatch", stage * 8 + 4 * usize::from(with_disk) + j);
                println!(
                    "\treturn sw_test_requests(data: {}, ends: {}, keys: {}, runs: {}, want: {})",
                    literal(&data),
                    literal(&ends),
                    literal(query),
                    store.runs.len(),
                    literal(&ans)
                );
            }
            if let Some(runs) = runs {
                store.runs = runs;
            }
        }
        for (lower, lo) in [
            Bound::Unbounded,
            Bound::Included(&[1][..]),
            Bound::Excluded(&[1][..]),
        ]
        .into_iter()
        .enumerate()
        {
            for (upper, hi) in [
                Bound::Unbounded,
                Bound::Included(&[5][..]),
                Bound::Excluded(&[5][..]),
            ]
            .into_iter()
            .enumerate()
            {
                for reverse in [false, true] {
                    for (limit, stop) in [(0, 0), (1, 0), (3, 0), (usize::MAX, 0), (usize::MAX, 2)]
                    {
                        for r in &store.runs {
                            r.adjacent.set(0);
                        }
                        let mut got = vec![];
                        store
                            .scan(
                                Range {
                                    lo,
                                    hi,
                                    limit,
                                    reverse,
                                },
                                &mut |key, value| {
                                    got.extend([key[0], value[0]]);
                                    got.len() != 2 * stop
                                },
                            )
                            .unwrap();
                        let a = store.runs[0].adjacent.get();
                        let b = store.runs[1].adjacent.get();
                        case("readscan", i);
                        i += 1;
                        println!("\treturn sw_test_scan(data: {}, ends: {}, lower: {lower}, upper: {upper}, reverse: {reverse}, limit: {limit}, stop: {stop}, want: {}, a: {a}, b: {b})",literal(&data),literal(&ends),literal(&got));
                    }
                }
            }
        }
    }
}

fn heap_vectors() {
    #[derive(Copy, Clone, Eq, PartialEq)]
    struct Item(u32);
    thread_local! {static COUNT:Cell<u64>=const {Cell::new(0)};}
    impl Ord for Item {
        fn cmp(&self, b: &Self) -> std::cmp::Ordering {
            COUNT.set(COUNT.get() + 1);
            self.0.cmp(&b.0)
        }
    }
    impl PartialOrd for Item {
        fn partial_cmp(&self, b: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(b))
        }
    }
    for (i, n) in [0u32, 1, 2, 3, 7, 12, 64, 127, 2, 17]
        .into_iter()
        .enumerate()
    {
        let mut keys: Vec<Item> = (0..n)
            .map(|k| Item(k.wrapping_mul(2654435761) % (n / 2).max(1)))
            .collect();
        if i >= 8 {
            keys = (0..n).rev().map(Item).collect();
        }
        let input: Vec<_> = keys.iter().map(|i| i.0 as u8).collect();
        COUNT.set(0);
        crate::reads::sort(&mut keys);
        let want: Vec<_> = keys.iter().map(|i| i.0 as u8).collect();
        case("heap", i);
        println!(
            "\treturn sw_test_heap(keys: {}, want: {}, comparisons: {})",
            literal(&input),
            literal(&want),
            COUNT.get()
        );
    }
    let directory = crate::WebDirectory::new(Fixture::new());
    let mut store = directory.open(Path::new(""), 1).unwrap();
    for (i, budget) in [0, 131071, 131072, 131073, 4194304].into_iter().enumerate() {
        store.options.index_cache_bytes = budget;
        let size = store.read_checksum_bytes();
        case("readtables", i);
        println!("\tif sw_read_table_bytes(budget: {budget})!={size}: return false");
        println!(
            "\treturn sw_read_tables(budget: {budget}, runs: 1, scalar: false)=={}",
            size != 0
        );
    }
}

fn bound_vectors() {
    use exact_store_api::{Bound, Range, Refusal, RESERVED_PREFIX};
    let mut i = 0;
    for (lo, hi) in [
        (&b"a"[..], &b"b"[..]),
        (b"b", b"a"),
        (b"a", b"a"),
        (b"", RESERVED_PREFIX),
        (RESERVED_PREFIX, b""),
        (b"a", RESERVED_PREFIX),
        (b"a", b""),
    ] {
        for lower in 0..3 {
            for upper in 0..3 {
                for limit in [0, 1] {
                    let bound = |id, key| match id {
                        1 => Bound::Included(key),
                        2 => Bound::Excluded(key),
                        _ => Bound::Unbounded,
                    };
                    let r = Range {
                        lo: bound(lower, lo),
                        hi: bound(upper, hi),
                        limit,
                        reverse: false,
                    };
                    let expected = match r.has_entries() {
                        Ok(yes) => u32::from(yes),
                        Err(e) => {
                            let side = if lower != 0 && exact_store_api::validate_key(lo).is_err() {
                                10
                            } else {
                                20
                            };
                            match e {
                                Refusal::KeyOutOfBounds { .. } => side + 1,
                                Refusal::ReservedKey => side + 2,
                                _ => unreachable!(),
                            }
                        }
                    };
                    case("readbounds", i);
                    i += 1;
                    println!("\treturn sw_scan_open(lo: {}, hi: {}, lower: {lower}, upper: {upper}, limit: {limit})=={expected}",literal(lo),literal(hi));
                }
            }
        }
    }
}
