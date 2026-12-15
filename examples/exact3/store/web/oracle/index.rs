include!("run_block_vectors.rs");
include!("answer_vectors.rs");
include!("reader_vectors.rs");
include!("cursor_vectors.rs");
use crate::{
    codecs::{case, status},
    journal::Files,
    literal,
};

fn add_raw(out: &mut Vec<u8>, level: usize, key: &[u8], off: u64, size: u32) {
    out.extend((key.len() as u16).to_le_bytes());
    out.extend(off.to_le_bytes());
    out.extend(size.to_le_bytes());
    if level % 64 == 1 {
        let mut filter = [0; 16];
        mark(&mut filter, hashed(key, None));
        out.extend(filter);
    }
    if level > 1 {
        out.extend(0x10203040u32.to_le_bytes());
    }
    out.extend(key);
}

fn page_vectors() {
    let mut i = 0;
    for level in [1, 2, 3, 65, 66, 67] {
        let (lo, size) = if level % 64 == 1 { (16, 12) } else { (200, 40) };
        let mut raw = vec![];
        add_raw(&mut raw, level, b"a", lo, size);
        let second = raw.len();
        add_raw(&mut raw, level, b"cd", lo + size as u64, size);
        let p = Page {
            entries: Rc::from(&raw[..]),
            offset: 300,
            level,
        };
        for (j, key) in [&b"0"[..], b"a", b"c", b"cd", b"e"].into_iter().enumerate() {
            case("runseek", level * 10 + j);
            println!("\tlet p={}", literal(&raw));
            for (mode, at, want) in [
                (0, 0, find(&p, Seek::First)),
                (1, 0, find(&p, Seek::Last)),
                (2, 0, find(&p, Seek::Key(key))),
                (3, 0, beside(&p, 0, false)),
                (4, second, beside(&p, second, true)),
                (3, second, beside(&p, second, false)),
                (4, 0, beside(&p, 0, true)),
            ] {
                println!("\tif sw_run_find(page: p, level: {level}, mode: {mode}, at: {at}, key: {})!={}: return false",literal(key),want.unwrap_or(u32::MAX as usize));
            }
            println!("\tvar f: FixedArray[u64,7]=fixed_new()");
            let (entry, end) = entry(&raw, second, level).unwrap();
            let start = second + 14;
            let fields = [
                entry.offset,
                entry.length.into(),
                entry.sum.into(),
                start as u64,
                (start + entry.filter.len()) as u64,
                (end - entry.first.len()) as u64,
                end as u64,
            ];
            println!("\tif not sw_run_entry(page: p, at: {second}, level: {level}, edit f: f.as_mut_slice()): return false");
            for (k, v) in fields.iter().enumerate() {
                println!("\tif f[{k}]!={v}: return false");
            }
            println!(
                "\treturn sw_run_order(a: {}, b: b\"cd\")=={}",
                literal(key),
                order(key, b"cd") as i32
            );
        }
        for change in 0..17 {
            let mut page = raw.clone();
            let mut first = Some(&b"a"[..]);
            let mut next = Some(&b"d"[..]);
            match change {
                1 => first = Some(b"b"),
                2 => next = Some(b"cd"),
                3 => {
                    page.pop();
                }
                4 => page[second + 2] += 1,
                5 => page[second + 2..second + 10].fill(255),
                6 => page[2] -= 1,
                7 => page[10..14].copy_from_slice(&10u32.to_le_bytes()),
                8 => page[10..14].copy_from_slice(&4194309u32.to_le_bytes()),
                9 => page[second..second + 2].fill(0),
                10 => {
                    let n = page.len();
                    page[n - 2] = b'0';
                }
                11 => page.clear(),
                12 => {
                    page.clear();
                    first = None;
                }
                13 => {
                    page.truncate(second);
                    page[10..14].copy_from_slice(&11u32.to_le_bytes());
                }
                14 => {
                    page.truncate(second);
                    page[10..14].copy_from_slice(&34u32.to_le_bytes());
                }
                15 => {
                    page.truncate(second);
                    page[10..14].copy_from_slice(&35u32.to_le_bytes());
                }
                16 => {
                    page.truncate(second);
                    page[10..14].copy_from_slice(&39u32.to_le_bytes());
                }
                _ => (),
            }
            let n = page.len();
            let sum = append_checksum(&mut page, None);
            let want = verify(&page, 300, level, 200, sum, first, next, None);
            case("runpage", i);
            i += 1;
            println!(
                "\tlet p={}\n\tvar f: FixedArray[u64,4]=fixed_new()",
                literal(&page)
            );
            println!("\tif sw_run_payload(page: p, checked: true, sum: {sum})!={n}: return false");
            println!(
                "\tif sw_run_payload(page: p, checked: true, sum: {})!=SW_NONE: return false",
                !sum
            );
            println!("\tlet ok=sw_run_verify(page: p.take({n}), at: 300, level: {level}, index_at: 200, first: {}, next: {}, has_first: {}, has_next: {}, edit result: f.as_mut_slice())",literal(first.unwrap_or_default()),literal(next.unwrap_or_default()),first.is_some(),next.is_some());
            match want {
                Err(_) => println!("\treturn not ok"),
                Ok((longest, named)) => {
                    let (a, b) = named.unwrap_or_default();
                    println!(
                        "\treturn ok and f[0]=={longest} and f[1]=={} and f[2]=={a} and f[3]=={b}",
                        named.is_some() as u8
                    );
                }
            }
        }
    }
}

fn point_vectors() {
    for (i, key) in [
        b"\x00".as_slice(),
        b"one",
        b"123456789",
        b"",
        b"\xff",
        b"abcdefghij",
    ]
    .into_iter()
    .enumerate()
    {
        let mut filter = [0; 16];
        let h = hashed(key, None);
        mark(&mut filter, h);
        let other = b"miss";
        case("runfilter", i);
        println!("\tvar f: FixedArray[u8,16]=fixed_new()\n\tif not sw_run_mark(edit filter: f.as_mut_slice(), hash: {h}): return false");
        println!(
            "\tif sa_compare(a: f.as_slice(), b: {})!=0: return false",
            literal(&filter)
        );
        println!(
            "\tif sw_run_admits(filter: f.as_slice(), hash: {h})!={}: return false",
            admits(&filter, key)
        );
        println!(
            "\treturn sw_run_admits(filter: f.as_slice(), hash: {})=={}",
            hashed(other, None),
            admits(&filter, other)
        );
    }
    let mut page = vec![];
    for (key, off, n) in [(b"a", 16, 12), (b"d", 28, 4097), (b"h", 4125, 20)] {
        add_raw(&mut page, 1, key, off, n);
    }
    let run = Run::new(
        File {
            number: 0,
            length: 4300,
            checksum: 0,
        },
        (1, 1, 0, 3),
        4145,
        Page {
            entries: Rc::from(&page[..]),
            offset: 4145,
            level: 1,
        },
        0,
    );
    for (i, input) in [
        b"0aabbddfhhz".as_slice(),
        b"a",
        b"h",
        b"dddee",
        b"dgh",
        b"efg",
        b"bc",
        b"z",
        b"0",
        b"012abcdfghij",
    ]
    .into_iter()
    .enumerate()
    {
        let mut keys: Vec<_> = input.chunks(1).enumerate().map(|(i, k)| (k, i)).collect();
        let mut reads = vec![];
        run.points(
            &mut Files::default(),
            &mut keys,
            &mut vec![None; input.len()],
            None,
            |_, block, _, group, _| {
                reads.extend(block.offset.to_le_bytes());
                reads.push(group[0].1 as u8);
                reads.push((group[0].1 + group.len()) as u8);
                Ok(())
            },
        )
        .unwrap();
        case("runpoints", i);
        println!(
            "\treturn sw_test_points(page: {}, keys: {}, reads: {})",
            literal(&page),
            literal(input),
            literal(&reads)
        );
    }
}

pub fn vectors() {
    block_vectors();
    answer_vectors();
    reader_vectors();
    cursor_vectors();
    pointer_vectors();
    builder_vectors();
    cache_vectors();
    open_vectors();
    page_vectors();
    point_vectors();
}

// Start from the one-block image used by checks/run.rs. Vary one
// field at a time and reseal outer checksums to reach deeper checks.
fn open_vectors() {
    for change in 0..35 {
        let lifted = match change {
            26 => 64,
            34 => 128,
            _ => 0,
        };
        let mut bytes = crate::format::header(3);
        if change == 2 {
            bytes[0] ^= 1;
        }
        if change == 3 {
            bytes = crate::format::header(2);
        }
        if change == 4 {
            bytes[15] ^= 1;
        }
        let empty = change == 23 || change == 24;
        let mut page = vec![];
        if !empty {
            let mut block = vec![1, 0, 1, 0, 0, 0, 7, 42];
            append_checksum(&mut block, None);
            bytes.extend(&block);
            add_raw(
                &mut page,
                lifted + 1,
                &[7],
                16,
                if change == 21 { 11 } else { 12 },
            );
        }
        let root_sum = append_checksum(&mut page, None);
        if change == 20 {
            page[0] ^= 1;
        }
        bytes.extend(&page);
        let mut footer = vec![];
        let size = match change {
            6 => u32::MAX,
            7 => 3,
            _ => page.len() as u32,
        };
        let root = match change {
            8 => 3,
            9 => 4097,
            10 => size as u16 + 1,
            _ => page.len() as u16,
        };
        let depth: u16 = match change {
            11 => 0,
            12 => 33,
            25 => 2,
            _ => 1,
        };
        footer.extend(size.to_le_bytes());
        footer.extend(root.to_le_bytes());
        footer.extend(depth.to_le_bytes());
        footer.extend((if change == 19 { !root_sum } else { root_sum }).to_le_bytes());
        let max_key: u64 = match change {
            22 => 0,
            27 => 1025,
            28 => 1024,
            _ => 1,
        };
        let rows: u64 = if change == 23 || change == 29 { 0 } else { 1 };
        let deletes: u64 = match change {
            13 => 2,
            14 | 15 => 1,
            _ => 0,
        };
        let last = if change == 30 { u64::MAX } else { 1 };
        footer.extend((rows | (max_key << 48)).to_le_bytes());
        footer.extend(deletes.to_le_bytes());
        footer.extend(last.to_le_bytes());
        let mut sum = append_checksum(&mut footer, None);
        if change == 5 {
            footer[2] ^= 1;
        }
        if change == 31 {
            footer[39] ^= 1;
        }
        if change == 32 {
            sum ^= 1;
        }
        bytes.extend(footer);
        if change == 1 {
            bytes.truncate(59);
        }
        let length = bytes.len() as u64 + u64::from(change == 33);
        let file = File {
            number: 0,
            length,
            checksum: sum,
        };
        let newer = match change {
            16 => Err(1),
            17 => Ok(1),
            18 => Ok(2),
            30 => Err(0),
            _ => Err(2),
        };
        let oldest = change != 15;
        let mut files = Files {
            slots: [Some(bytes.clone()), None],
            ..Default::default()
        };
        let result = Run::open(&mut files, file, (newer, oldest, lifted), 0);
        let mut fields = vec![];
        let code = match result {
            Err(e) => status(e),
            Ok(r) => {
                for value in [
                    r.index_at,
                    r.root.level as u64,
                    root_sum as u64,
                    r.max_key as u64,
                    r.last,
                    r.deletes,
                    r.rows,
                ] {
                    fields.extend(value.to_le_bytes());
                }
                0
            }
        };
        let mut trace = vec![];
        for (off, call) in files.offsets.iter().zip(files.calls.iter().skip(1)) {
            trace.extend(off.to_le_bytes());
            trace.extend((call.2 as u32).to_le_bytes());
        }
        case("runopen", change);
        println!("\treturn sw_test_open_run(image: {}, trace: {}, length: {length}, expected: {sum}, newer: {}, newest: {}, oldest: {oldest}, lifted: {lifted}, code: {code}, fields: {})",literal(&bytes),literal(&trace),newer.unwrap_or_else(|n|n),newer.is_err(),literal(&fields));
    }
}

fn cache_vectors() {
    for (i, limit) in [0, 14, 15, 19, 30, 31, 45, 46, 75, 120]
        .into_iter()
        .enumerate()
    {
        let mut cache = Cache {
            limit: 0,
            held: 0,
            hand: 0,
            pages: vec![],
        };
        let mut events = vec![];
        let mut want = vec![];
        for (op, off, n) in [
            (0, 0, limit),
            (2, 40, 11),
            (2, 80, 11),
            (2, 20, 11),
            (2, 60, 11),
            (1, 20, 0),
            (1, 80, 0),
            (1, 70, 0),
            (2, 10, 12),
            (1, 60, 0),
            (2, 70, 11),
            (2, 30, 11),
            (0, 0, 31),
            (1, 70, 0),
            (2, 90, 25),
            (0, 0, 0),
            (2, 50, 5),
        ] {
            events.extend([op, off, n]);
            let mut hit = 255;
            match op {
                0 => {
                    cache.limit = n as usize;
                    cache.trim(0, n as usize);
                }
                1 => {
                    if let Some(page) = cache.get(off as u64) {
                        hit = cache
                            .pages
                            .iter()
                            .position(|(_, p)| p.offset == page.offset)
                            .unwrap() as u8;
                    }
                }
                _ => cache.put(Page {
                    entries: Rc::from(vec![off; n as usize]),
                    offset: off as u64,
                    level: 1,
                }),
            }
            want.extend([
                hit,
                cache.held as u8,
                cache.hand as u8,
                cache.pages.len() as u8,
            ]);
            for (marked, page) in &cache.pages {
                want.extend([
                    page.offset as u8,
                    (page.entries.len() + 4) as u8,
                    *marked as u8,
                ]);
            }
        }
        case("runcache", i);
        println!(
            "\treturn sw_test_cache(events: {}, want: {})",
            literal(&events),
            literal(&want)
        );
    }
}

fn builder_vectors() {
    for (i, (blocks, key)) in [
        (0, 0),
        (1, 1024),
        (136, 1),
        (1024, 100),
        (500000, 1024),
        (5_000_000, 8),
    ]
    .into_iter()
    .enumerate()
    {
        case("runbound", i);
        println!(
            "\treturn sw_index_bound(blocks: {blocks}, key: {key})=={}",
            index_bound(blocks, key)
        );
    }
    for (i, (used, k, v)) in [
        (0, 1, 4099),
        (1, 1, 4084),
        (1, 1, 4085),
        (1, 1, 4086),
        (4085, 1, 0),
        (4086, 1, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let mut block = BlockBuilder::default();
        block.bytes.resize(used, 0);
        let fits = block.fits(&vec![1; k], Some(&vec![2; v]));
        case("runfits", i);
        println!("\treturn sw_build_fits(used: {used}, key: {k}, value: {v})=={fits}");
    }
    for (i, (count, len, lift)) in [
        (0, 0, 0),
        (1, 1, 0),
        (1, 64, 64),
        (3, 1024, 0),
        (4, 1024, 0),
        (4, 1024, 64),
    ]
    .into_iter()
    .enumerate()
    {
        let mut tree = Tree::default();
        tree.depth = lift;
        let key = vec![7; len];
        let filter = vec![42; if lift == 0 { 16 } else { 20 }];
        for j in 0..count {
            tree.push(&key, 16 + j * 12, 12, &filter);
        }
        let leaves = tree.page(700).unwrap();
        let mut end = 700 + leaves.len() as u64;
        let root = tree.page(end).unwrap_or_default();
        end += root.len() as u64;
        if !root.is_empty() {
            assert!(tree.page(end).is_none());
        }
        let (footer, _) = tree.footer(end, (count, 0), len, 11).unwrap();
        case("runbuild", i);
        println!("\treturn sw_test_index(key: {}, filter: {}, leaves: {}, root: {}, footer: {}, count: {count}, lift: {lift})",literal(&key),literal(&filter),literal(&leaves),literal(&root),literal(&footer));
    }
}

fn pointer_vectors() {
    let mut filter = [0; FILTER];
    let (b, entry) = pointer_fixture::block(&mut filter);
    let mut run = pointer_fixture::run();
    let rows = PointerRows::checked(&entry, &b).unwrap();
    let mut data = DataBlock::default();
    rows.load(&b, &mut data);
    for (i, key) in [b"0", b"a", b"b", b"c"].into_iter().enumerate() {
        let mut group = [(&key[..], 1)];
        let mut answers = vec![None; 2];
        rows.answer(&b, &mut group, &mut answers);
        case("ptranswer", i);
        println!(
            "\tlet p={}\n\tlet j=sw_pointer_answer(b: p, key: {}, k: 1)",
            literal(&b),
            literal(key)
        );
        match &answers[1] {
            None => println!("\treturn j==SW_NONE"),
            Some(bytes) => {
                println!(
                    "\tif sw_pointer_mark(position: 1, pointed: {POINTED})!={}: return false",
                    group[0].1
                );
                println!(
                    "\tif j!= {}: return false",
                    (data.entries[i - 1].0 & !TAG) + data.entries[i - 1].1
                );
                println!(
                    "\treturn sa_compare(a: p.tail(j).take(20), b: {})==0",
                    literal(bytes)
                );
            }
        }
    }
    for i in 0..7 {
        let mut block = Entry { ..entry };
        let mut next = Some(b"c".as_slice());
        match i {
            1 => block.sum ^= 1,
            2 => block.filter = &[0; 16],
            3 => block.first = b"b",
            4 => next = Some(b"b"),
            5 => next = None,
            6 => run.max_key = 0,
            _ => (),
        }
        case("ptrmatch", i);
        let yes = rows.matches(&b, &run, &block, next);
        println!("\treturn sw_pointer_matches(b: {}, filter: {}, saved: {}, first: {}, next: {}, k: 1, max_key: {}, level: 65, sum: {}, has_next: {}, observe: false)=={yes}",literal(&b),literal(block.filter),literal(entry.filter),literal(block.first),literal(next.unwrap_or_default()),run.max_key,block.sum,next.is_some());
    }
    for i in 0..10 {
        let mut page = b.clone();
        match i {
            1 => page.clear(),
            2 => page.truncate(9),
            3 => page[0] = 0,
            4 => page[5] = 0,
            5 => page[27] = 2,
            6 => page[32] = 0,
            7 => page[2] = 19,
            8 => page.truncate(30),
            9 => page.truncate(57),
            _ => (),
        }
        case("ptrlayout", i);
        println!("\tlet b={}\n\tlet n=sw_pointer_check(b: b)", literal(&page));
        let checked = PointerRows::checked(&entry, &page);
        println!("\tif n!={}: return false", checked.is_some() as u32);
        if checked.is_some() {
            for (j, e) in data.entries.iter().enumerate() {
                println!(
                    "\tif sw_pointer_start(k: n, n: b.len, row: {j})!={}: return false",
                    e.0 & !TAG
                );
            }
            println!("\tif sw_pointer_start(k: n, n: b.len, row: 2)!=SW_NONE: return false");
        }
        let mut left = page.as_slice();
        let value = part_entry(&run, &mut left);
        let consumed = page.len() - left.len();
        println!("\tvar f: FixedArray[u32,2]=fixed_new()\n\tif sw_part_entry(b:, level: 65, edit f: f.as_mut_slice())!={consumed}: return false");
        if let Some((key, Some(value))) = value {
            println!(
                "\tif f[0]!={} or f[1]!={}: return false",
                key.len(),
                value.len()
            );
        }
        println!(
            "\treturn sw_part_flagged(b:, level: 65)=={}",
            pointer_tag(&run, &page) != 0
        );
    }
    for (i, (k, p)) in [(b"key".as_slice(), [3; 20]), (b"z", [42; 20])]
        .into_iter()
        .enumerate()
    {
        let mut block = BlockBuilder::default();
        block.push_pointer(k, &p, None, None);
        case("ptrpack", i);
        println!("\tvar b: FixedArray[u8,64]=fixed_new()\n\tlet n=sw_part_put(edit dst: b.as_mut_slice(), key: {}, pointer: {})\n\treturn sa_compare(a: b.as_slice().take(n), b: {})==0",literal(k),literal(&p),literal(&block.bytes));
    }
    for (i, level) in [1, 3, 65, 66, 96].into_iter().enumerate() {
        run.root.level = level;
        case("ptrbound", i);
        println!(
            "\tif sw_index_read_bound(level: {level}, opening: false)!={}: return false",
            run.index_read_bound()
        );
        println!(
            "\treturn sw_index_read_bound(level: 0, opening: true)=={}",
            Run::open_read_bound()
        );
    }
    let mut i = 0;
    for reverse in [false, true] {
        for (l, lo) in [
            Bound::Unbounded,
            Bound::Included(&b"a"[..]),
            Bound::Excluded(b"a"),
            Bound::Excluded(b"b"),
        ]
        .into_iter()
        .enumerate()
        {
            for (h, hi) in [
                Bound::Unbounded,
                Bound::Included(&b"a"[..]),
                Bound::Excluded(b"a"),
                Bound::Excluded(b"b"),
                Bound::Included(b"c"),
            ]
            .into_iter()
            .enumerate()
            {
                let mut cursor = Cursor::new(reverse, true, [None, None], 0);
                rows.load(&b, &mut cursor.data);
                cursor.index = Some(reverse as usize);
                let n = cursor.limit_block((lo, hi));
                let at = cursor.index.unwrap_or(u32::MAX as usize);
                let done = cursor.done as u32;
                case("ptrinterval", i);
                i += 1;
                println!("\treturn sw_test_interval(keys: b\"ab\", lower: {}, upper: {}, lo: b\"{}\", hi: b\"{}\", reverse: {reverse}, n: {n}, at: {at}, done: {done})",[0,1,2,2][l],[0,1,2,2,1][h],["","a","a","b"][l],["","a","a","b","c"][h]);
            }
        }
    }
}
