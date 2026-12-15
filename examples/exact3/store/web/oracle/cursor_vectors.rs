fn cursor_vectors() {
    let mut page = vec![];
    for (key, off, n) in [(b"a", 16, 12), (b"d", 28, 4097), (b"h", 4125, 20)] {
        add_raw(&mut page, 1, key, off, n);
    }
    let bound = |tag, key| match tag {
        0 => Bound::Unbounded,
        1 => Bound::Included(key),
        _ => Bound::Excluded(key),
    };
    let mut i = 0;
    for empty in [true, false] {
        let raw = if empty { &[][..] } else { page.as_slice() };
        let run = Run::new(
            File {
                number: 0,
                length: 4300,
                checksum: 0,
            },
            (1, 1, 0, 9),
            4145,
            Page {
                entries: Rc::from(raw),
                offset: 4145,
                level: 1,
            },
            0,
        );
        for reverse in [false, true] {
            for cached in [false, true] {
                for (low, lo, high, hi) in [(0, b"", 0, b"".as_slice())]
                    .into_iter()
                    .map(|(a, b, c, d)| (a, b.as_slice(), c, d))
                    .chain([
                        (1, b"0".as_slice(), 1, b"a".as_slice()),
                        (1, b"a", 2, b"a"),
                        (2, b"a", 2, b"h"),
                        (1, b"d", 1, b"d"),
                        (0, b"", 2, b"d"),
                        (1, b"0", 1, b"0"),
                        (1, b"d", 2, b"g"),
                        (2, b"h", 0, b""),
                        (1, b"z", 1, b"z"),
                        (1, b"c", 1, b"f"),
                        (1, b"0", 2, b"0"),
                        (1, b"e", 2, b"i"),
                    ])
                {
                    let mut cursor = Cursor::new(reverse, cached, [None, None], 0);
                    let mut reads = vec![];
                    let mut files = Files::default();
                    for _ in 0..15 {
                        cursor
                            .load(
                                &run,
                                &mut files,
                                (bound(low, lo), bound(high, hi)),
                                |_, entry, _, data, _| {
                                    reads.push(entry.first[0]);
                                    data.entries = vec![(0, 1, None, None); 3];
                                    Ok(())
                                },
                            )
                            .unwrap();
                        if cursor.index.is_none() {
                            break;
                        }
                        cursor.advance();
                    }
                    assert!(cursor.done && cursor.index.is_none());
                    case("cursorwalk", i);
                    i += 1;
                    println!("\treturn sw_test_cursor_walk(page: {}, lo: {}, hi: {}, reads: {}, low: {low}, high: {high}, reverse: {reverse}, cache: {cached}, visited: {})",literal(raw),literal(lo),literal(hi),literal(&reads),cursor.started);
                    if empty {
                        break;
                    }
                }
            }
        }
        if empty {
            continue;
        }
        for (j, seek) in [
            Seek::First,
            Seek::Last,
            Seek::Key(b"a"),
            Seek::Key(b"d"),
            Seek::Key(b"z"),
        ]
        .into_iter()
        .enumerate()
        {
            let mut path = Path::default();
            path.push(run.root.clone(), 0);
            path.push(run.root.clone(), 0);
            let ceiling = path.next(1).unwrap().to_vec();
            let key = if let Seek::Key(k) = seek {
                Some(k)
            } else {
                None
            };
            run.seek(&mut Files::default(), &mut path, seek, false)
                .unwrap();
            case("cursorpath", j);
            println!(
                "\treturn sw_run_path(depth: 2, keyed: {}, bounded: true, key: {}, upper: {})=={}",
                key.is_some(),
                literal(key.unwrap_or_default()),
                literal(&ceiling),
                if path.len == 1 { 3 } else { 2 }
            );
        }
    }
    let mut i = 0;
    for reverse in [false, true] {
        for cached in [false, true] {
            for count in [1, 2, 7] {
                let mut cursor = Cursor::new(reverse, cached, [None, None], 0);
                cursor.data.entries = vec![(0, 1, None, None); count];
                cursor.index = Some(if reverse { count - 1 } else { 0 });
                case("cursorrow", i);
                i += 1;
                println!("\tvar at=sw_cursor_index(count: {count}, at: 0, reverse: {reverse}, initial: true)");
                for _ in 0..count {
                    println!("\tif at!={}: return false", cursor.index.unwrap());
                    cursor.advance();
                    println!("\tat=sw_cursor_index(count: {count}, at: at, reverse: {reverse}, initial: false)");
                    println!(
                        "\tif sw_cursor_drop(at: at, cached: {cached})!={}: return false",
                        cursor.data.len() == 0
                    );
                    println!(
                        "\tif sw_cursor_lacks(present: at!=SW_NONE, done: false)!={}: return false",
                        cursor.lacks()
                    );
                }
                cursor.done = true;
                println!(
                    "\treturn sw_cursor_lacks(present: false, done: true)=={}",
                    cursor.lacks()
                );
            }
        }
    }
}
