fn answer_vectors() {
    use crate::format::encode_entry;
    let run = |p: &[u8], level, maximum, cache| {
        Run::new(
            File {
                number: 0,
                length: 200,
                checksum: 0,
            },
            (maximum, 1, 1, 3),
            100,
            Page {
                entries: Rc::from(p),
                offset: 135,
                level,
            },
            cache,
        )
    };
    let mut index = 0;
    for pointed in [false, true] {
        let mut filter = [0; FILTER];
        let (b, entry, r) = if pointed {
            let (b, e) = pointer_fixture::block(&mut filter);
            (b, e, pointer_fixture::run())
        } else {
            let mut b = vec![];
            for (key, value) in [
                (b"a", Some(b"v".as_slice())),
                (b"c", None),
                (b"e", Some(b"")),
            ] {
                encode_entry(&mut b, key, value);
                mark(&mut filter, hashed(key, None));
            }
            let sum = append_checksum(&mut b, None);
            let e = Entry {
                offset: 0,
                length: b.len() as u32,
                first: b"a",
                sum,
                filter: &filter,
            };
            (b, e, run(&[], 1, 1, 0))
        };
        let mut raw = vec![0; entry.offset as usize];
        raw.extend(&b);
        let mut files = Files::default();
        files.slots[r.file.number as usize] = Some(raw);
        let mut group: Vec<_> = b"0aabbccdeeg"
            .chunks(1)
            .enumerate()
            .map(|(i, k)| (k, i))
            .collect();
        let mut answers = vec![None; group.len()];
        r.read_points(
            &mut files,
            &entry,
            (None, None, None),
            &mut group,
            &mut answers,
        )
        .unwrap();
        for (i, ((key, pos), answer)) in group.iter().zip(answers).enumerate() {
            case("runhit", index);
            index += 1;
            println!("\treturn sw_test_run_hit(block: {}, level: {}, asked: {}, position: {i}, held: {HELD}, marked: {pos}, value: {}, some: {})",literal(&b[..b.len()-4]),r.root.level,literal(key),literal(answer.as_deref().unwrap_or_default()),answer.is_some());
        }
    }
    for (i, size) in [4095, 4096, 4097, 4098].into_iter().enumerate() {
        let mut filter = [0; FILTER];
        mark(&mut filter, hashed(b"a", None));
        let mut b = vec![];
        let v: Vec<_> = (0..size - 11).map(|j| (j % 251) as u8).collect();
        encode_entry(&mut b, b"a", Some(&v));
        let sum = append_checksum(&mut b, None);
        assert_eq!(b.len(), size);
        let e = Entry {
            offset: 0,
            length: size as u32,
            first: b"a",
            sum,
            filter: &filter,
        };
        let mut files = Files {
            slots: [Some(b), None],
            ..Default::default()
        };
        let mut group = [(b"a".as_slice(), 1), (b"a".as_slice(), 0)];
        let mut answers = vec![None; 2];
        run(&[], 1, 1, 0)
            .read_points(&mut files, &e, (None, None, None), &mut group, &mut answers)
            .unwrap();
        case("runlarge", i);
        println!("\tlet op=sw_run_answer(asked: b\"a\", key: b\"a\", size: {size}, deleted: false, past: false)");
        for ((_, pos), answer) in group.iter().zip(&answers) {
            let want = answer.as_deref().unwrap();
            println!("\tif not sw_test_run_large(size: {size}, op:, held: {HELD}, marked: {pos}, n: {}, sum: {}): return false",want.len(),hashed(want,None));
        }
        println!("\treturn true");
    }
    let mut index = 0;
    for size in [12, 4096, 4097] {
        for full in [false, true] {
            let mut p = vec![];
            add_raw(&mut p, 1, b"a", 16, size);
            if full {
                p[14..30].fill(255);
            }
            for key in [b"a", b"b"] {
                let got = run(&p, 1, 1, 0)
                    .may_hold(&mut Files::default(), &mut Path::default(), key)
                    .unwrap();
                case("runlookup", index);
                index += 1;
                println!("\treturn sw_run_possible(first: b\"a\", key: {}, size: {size}, filter: {}, hash: {})=={got}",literal(key),literal(&p[14..30]),hashed(key,None));
            }
        }
    }
    let mut index = 0;
    for cache in [0, 128] {
        for cached in [false, true] {
            for maximum in [0, 1, 2] {
                for size in [35, 4096, 4097] {
                    let mut leaf = vec![];
                    add_raw(&mut leaf, 1, b"a", 16, 12);
                    let sum = append_checksum(&mut leaf, None);
                    let mut b = vec![0; 100];
                    b.extend(&leaf);
                    b.resize(100 + size as usize, 0);
                    let mut files = Files {
                        slots: [Some(b), None],
                        ..Default::default()
                    };
                    let r = run(&[], 2, maximum, cache);
                    let e = Entry {
                        first: b"a",
                        offset: 100,
                        length: size,
                        sum,
                        filter: &[],
                    };
                    let mut ok = 0;
                    for _ in 0..2 {
                        if r.page(&mut files, 1, &e, None, (cached, None)).is_ok() {
                            ok += 1;
                        }
                    }
                    case("runpageio", index);
                    index += 1;
                    println!("\treturn sw_test_run_page_io(available: {}, cached: {cached}, size: {size}, maximum: {maximum}, reads: {}, misses: {}, want: {ok})",cache!=0,files.calls.len(),r.fetched.get());
                }
            }
        }
    }
}
