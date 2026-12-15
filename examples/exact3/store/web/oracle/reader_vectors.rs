fn reader_vectors() {
    use crate::format::encode_entry;
    let run = |page: &[u8], level, maximum, deletes, index| {
        Run::new(
            File {
                number: 0,
                length: index + 40,
                checksum: 0,
            },
            (maximum, 1, deletes, 9),
            index,
            Page {
                entries: Rc::from(page),
                offset: index,
                level,
            },
            0,
        )
    };
    for change in 0..18 {
        let mut b = vec![];
        let mut filter = [0; FILTER];
        let keys = match change {
            0 => b"".as_slice(),
            1 => b"aa",
            2 => b"acb",
            3 => b"ba",
            4 => b"a",
            _ => b"ace",
        };
        for &c in keys {
            let key = if change == 6 { vec![c, 0] } else { vec![c] };
            let value = if change == 7 && c == b'c' {
                None
            } else {
                Some(&b"row"[..])
            };
            encode_entry(&mut b, &key, value);
            mark(&mut filter, hashed(&key, None));
        }
        if change == 8 {
            b.push(2);
        }
        if change == 9 {
            filter[1] ^= 1;
        }
        if change == 10 {
            b[0] = 255;
        }
        let sum = append_checksum(&mut b, None);
        if change == 11 {
            b[0] ^= 1;
        }
        let len = b.len();
        let maximum = if change == 6 || change == 15 { 1 } else { 4 };
        let deletes = u64::from(change != 7);
        let mut files = Files {
            slots: [Some(b.clone()), None],
            ..Default::default()
        };
        let level = if change >= 16 { 65 } else { 1 };
        let sum = if change == 16 { sum ^ 1 } else { sum };
        let r = run(&[], level, maximum, deletes, len as u64);
        let next = match change {
            12 => Some(b"e".as_slice()),
            13 => Some(b"d".as_slice()),
            14 => Some(b"f".as_slice()),
            _ => None,
        };
        let first = if change == 5 {
            b"b".as_slice()
        } else {
            b"a".as_slice()
        };
        let entry = Entry {
            offset: 0,
            length: len as u32,
            first,
            sum,
            filter: &filter,
        };
        let mut got = vec![];
        let mut dst = vec![0; len];
        let result = r.read_entries(
            &mut files,
            &entry,
            (next, None, None),
            &mut dst,
            &mut |_, key, _, _| got.push(key[0]),
        );
        let expected = match result {
            Ok(()) => 0,
            Err(Refusal::CannotRecover(s)) => match s.as_str() {
                "run block checksum failed" => 1,
                "run block has an invalid entry" => 2,
                "run block entries are out of bounds" => 3,
                "run block is empty or its filter is not its keys'" => 4,
                _ => panic!("{s}"),
            },
            other => panic!("{other:?}"),
        };
        case("runread", change);
        println!("\treturn sw_test_read(page: {}, first: {}, next: {}, expected: {}, visited: {}, level: {level}, sum: {sum}, maximum: {maximum}, deletes: {})=={expected}",literal(&b),literal(first),literal(next.unwrap_or_default()),literal(&filter),literal(&got),deletes>0);
    }
    let mut b = vec![];
    let mut page = vec![];
    let mut filter = [0; FILTER];
    for key in [b"a", b"d", b"h"] {
        let at = b.len();
        let mut data = vec![];
        encode_entry(&mut data, key, Some(b"v"));
        append_checksum(&mut data, None);
        add_raw(&mut page, 1, key, at as u64, data.len() as u32);
        b.extend(data);
    }
    mark(&mut filter, hashed(b"a", None));
    let r = run(&page, 1, 1, 0, b.len() as u64);
    let mut i = 0;
    for most in [0, 11, 12, 13, 16, 24, 64] {
        for (start, held) in [(0, 0), (0, 12), (0, 11), (0, 36), (1, 12)] {
            let mut files = Files {
                slots: [Some(b.clone()), None],
                ..Default::default()
            };
            let mut data = DataBlock::default();
            let entry = Entry {
                offset: 0,
                length: 12,
                first: b"a",
                sum: 0,
                filter: &filter,
            };
            let mut ahead = Ahead(start, b[..held].to_vec(), most);
            r.read_block(
                &mut files,
                &entry,
                (Some(b"d"), None, (most > 0).then_some(&mut ahead)),
                &mut data,
                i % 2 == 0,
            )
            .unwrap();
            let op = if files.calls.is_empty() {
                1
            } else if ahead.1.len() != held || ahead.0 != start {
                2
            } else {
                0
            };
            case("runstorage", i);
            println!("\tvar plan: FixedArray[u64,2]=fixed_new()\n\tvar dst: FixedArray[u8,12]=fixed_new()");
            println!(
                "\tif sw_run_buffer(have: 0, size: 12, cached: {})!={}: return false",
                i % 2 == 0,
                data.bytes.len()
            );
            println!("\tif sw_run_ahead(edit plan: plan.as_mut_slice(), index: 36, at: 0, size: 12, start: {start}, held: {held}, most: {most}, ahead: {}, force: false)!={op}: return false",most>0);
            if op == 2 {
                println!("\tif plan[0]!={}: return false", files.calls[0].2);
            }
            println!("\treturn sw_run_copy(held: {}, offset: plan[1], edit dst: dst.as_mut_slice()) and sa_compare(a: dst.as_slice(), b: {})==0",literal(&b),literal(&data.bytes[..12]));
            i += 1;
        }
    }
    let mut i = 0;
    for most in [0, 12, 24, 48] {
        for room in [0, 11, 12, 13, 24, 50] {
            for upper in [
                Bound::Excluded(b"a".as_slice()),
                Bound::Included(b"a".as_slice()),
                Bound::Unbounded,
            ] {
                let mut files = Files {
                    slots: [Some(b.clone()), None],
                    ..Default::default()
                };
                let mut cur = Cursor::new(false, false, [None, None], most);
                let mut positioned = false;
                let ready = cur
                    .load_forward(
                        &r,
                        &mut files,
                        (Bound::Unbounded, upper),
                        &mut positioned,
                        || room,
                    )
                    .unwrap();
                case("runforward", i);
                let high = match upper {
                    Bound::Unbounded => 0,
                    Bound::Included(_) => 1,
                    _ => 2,
                };
                println!("\tif sw_forward_seek(positioned: false, started: false, lower: false, bound: {}, room: {room})!=1: return false",r.index_read_bound());
                println!("\tlet within=sw_forward_within(first: b\"a\", bound: b\"a\", high: {high})\n\tif within=={}: return false",cur.done);
                if !cur.done {
                    println!("\tlet n=sw_forward_budget(at: 0, size: 12, start: 0, held: 0, most: {most}, room: {room})");
                    println!("\tif (n!=SW_LIMIT)!={ready}: return false");
                    if ready {
                        let read = files.calls[0].2;
                        println!("\tvar plan: FixedArray[u64,2]=fixed_new()\n\tlet op=sw_run_ahead(edit plan: plan.as_mut_slice(), index: 36, at: 0, size: 12, start: 0, held: 0, most: n, ahead: n!=0, force: false)");
                        println!("\tif (op==0 and {read}!=12) or (op==2 and plan[0]!={read}): return false");
                    } else {
                        let before = positioned;
                        assert!(cur
                            .load_forward(
                                &r,
                                &mut files,
                                (Bound::Unbounded, upper),
                                &mut positioned,
                                || 64
                            )
                            .unwrap());
                        println!("\tif sw_forward_seek(positioned: {before}, started: true, lower: false, bound: 0, room: 64)!=0: return false");
                    }
                }
                println!("\treturn true");
                i += 1;
            }
        }
    }
    for room in [0, 11, 12, 23, 24] {
        let mut files = Files {
            slots: [Some(b.clone()), None],
            ..Default::default()
        };
        let mut cur = Cursor::new(false, false, [None, None], 36);
        let mut positioned = false;
        assert!(cur
            .load_forward(
                &r,
                &mut files,
                (Bound::Unbounded, Bound::Unbounded),
                &mut positioned,
                || 36
            )
            .unwrap());
        cur.finish_block();
        let ready = cur
            .load_forward(
                &r,
                &mut files,
                (Bound::Unbounded, Bound::Unbounded),
                &mut positioned,
                || room,
            )
            .unwrap();
        case("runforward", i);
        i += 1;
        assert!(ready && files.calls.len() == 1);
        println!("\tif sw_forward_seek(positioned: false, started: true, lower: false, bound: 0, room: {room})!=5: return false");
        println!("\tlet limit=sw_forward_budget(at: 12, size: 12, start: 0, held: 36, most: 36, room: {room})");
        println!(
            "\tvar plan: FixedArray[u64,2]=fixed_new()\n\tif limit!={}: return false",
            cur.ahead.2
        );
        println!("\treturn sw_run_ahead(edit plan: plan.as_mut_slice(), index: 36, at: 12, size: 12, start: 0, held: 36, most: limit, ahead: true, force: false)==1 and plan[1]==12");
    }
    for room in [0, 4095] {
        let deep = run(&[], 2, 1, 0, 45);
        let mut cur = Cursor::new(false, false, [None, None], 128);
        let mut positioned = false;
        let ready = cur
            .load_forward(
                &deep,
                &mut Files::default(),
                (Bound::Unbounded, Bound::Unbounded),
                &mut positioned,
                || room,
            )
            .unwrap();
        case("runforward", i);
        i += 1;
        println!("\treturn (sw_forward_seek(positioned: false, started: false, lower: false, bound: {}, room: {room})!=SW_NONE)=={ready}",deep.index_read_bound());
    }
}
