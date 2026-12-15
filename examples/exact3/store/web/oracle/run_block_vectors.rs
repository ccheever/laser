fn block_vectors() {
    let mut i = 0;
    for part in [false, true] {
        for mode in 0..5 {
            if mode == 3 && !part {
                continue;
            }
            for cached in [false, true] {
                let mut tree = if part {
                    Tree::part(Rc::new(Wide::new()))
                } else {
                    Tree::default()
                };
                let mut b = BlockBuilder::default();
                let hash = cached.then_some(0x01234567);
                let key = b"first";
                let value = match mode {
                    1 => None,
                    2 => Some(b"".as_slice()),
                    3 => Some([17; 20].as_slice()),
                    _ => Some(b"second".as_slice()),
                };
                if mode == 3 {
                    b.push_pointer(key, value.unwrap(), hash, None);
                } else if mode != 4 {
                    b.push(key, value, hash, None);
                }
                let data = if part {
                    b.finish_part(23, &mut tree, None)
                } else {
                    b.finish(23, &mut tree, None)
                };
                case("runfinish", i);
                i += 1;
                println!("\treturn sw_test_run_finish(key: {}, value: {}, mode: {mode}, part: {part}, hash: {}, want: {}, leaf: {}, ok: {})",literal(key),literal(value.unwrap_or_default()),hash.unwrap_or_else(||hashed(key,None)),literal(data.as_deref().unwrap_or_default()),literal(&tree.leaves),data.is_ok());
            }
        }
    }
    let mut i = 0;
    for start in [0, 6, 9] {
        for key in [1, 3] {
            for value in [None, Some(0), Some(2)] {
                for pointer in [false, true] {
                    let data = DataBlock {
                        bytes: (10..24).collect(),
                        entries: vec![(
                            if pointer { start | TAG } else { start },
                            key,
                            value,
                            None,
                        )],
                    };
                    let mut cursor = Cursor::new(false, false, [None, None], 0);
                    cursor.data = data;
                    cursor.index = Some(0);
                    let (k, v) = cursor.entry().unwrap();
                    case("runaccess", i);
                    i += 1;
                    println!("\tvar f: FixedArray[u32,4]=fixed_new()");
                    println!("\tif not sw_block_range(edit f: f.as_mut_slice(), length: 14, start: {}, tag: {TAG}, key: {key}, value: {}): return false",cursor.data.entries[0].0,value.map_or(u32::MAX,|n|n as u32));
                    println!("\tlet data={}", literal(&cursor.data.bytes));
                    println!("\tif f[3]!={} or sa_compare(a: data.tail(f[0]).take(f[1]-f[0]), b: {})!=0: return false",u8::from(cursor.pointer()),literal(k));
                    println!(
                        "\treturn sa_compare(a: data.tail(f[1]).take(f[2]-f[1]), b: {})==0",
                        literal(v.unwrap_or_default())
                    );
                }
            }
        }
    }
    let mut i = 0;
    for level in [1, 2, 65, 66, 129, 130] {
        for two in [false, true] {
            let mut path = Path::default();
            let mut p = vec![];
            add_raw(&mut p, level, b"one", 16, 12);
            if two {
                add_raw(&mut p, level, b"three", 28, 13);
            }
            let page = Page {
                entries: Rc::from(&p[..]),
                level,
                offset: 50,
            };
            path.push(page.clone(), 0);
            let key = path.next(1);
            let is_block = path.block().is_some();
            case("runlevel", i);
            i += 1;
            println!(
                "\tlet page={}\n\tvar range: FixedArray[u32,2]=fixed_new()",
                literal(&p)
            );
            println!("\tif sw_path_leaf(level: {level})!={is_block}: return false");
            println!("\tif sw_path_key(page:, at: 0, level: {level}, edit range: range.as_mut_slice())!={}: return false",key.is_some());
            println!(
                "\treturn sa_compare(a: page.tail(range[0]).take(range[1]-range[0]), b: {})==0",
                literal(key.unwrap_or_default())
            );
        }
    }
    for (i, n) in [0, 1, 2, 31, 32, 33].into_iter().enumerate() {
        let mut path = Path::default();
        let mut r = pointer_fixture::run();
        for j in 0..n {
            path.push(r.root.clone(), j);
        }
        let len = path.len;
        let top = path.top().map_or(u32::MAX, |(_, at)| *at as u32);
        if len > 0 {
            path.pop();
        }
        r.index_at = 16 + n as u64;
        case("runsteps", i);
        println!("\tvar depth: u32=0\n\tfor j in 0..<{n}:\n\t\tlet slot=sw_path_slot(depth:, pushing: true)\n\t\tif slot!=SW_NONE: depth=slot+1");
        println!("\tif depth!={len} or sw_path_slot(depth:, pushing: false)!={top}: return false");
        println!(
            "\treturn sw_run_data_bytes(index: {})=={}",
            r.index_at,
            r.data_bytes()
        );
    }
}
