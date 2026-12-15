include!(env!("SW_PINS"));
pub(super) fn cases() {
    use super::case;
    let mut i = 0;
    for small in [true, false] {
        for n in [0, 1, 2, 7, 9, 64, 127, 254, 255, 256] {
            let mut cache = PageCache::default();
            let pin = if small { small_page(1) } else { page(1) };
            if n > 0 {
                cache.entries = Vec::with_capacity(TABLE_SLOTS);
            }
            for j in 0..n {
                cache.entries.push(Slot {
                    place: ((j / 2) as u32, (j % 2) as u64 * 4096),
                    page: pin.clone(),
                    last_used: ((j + 7) % n) as u64,
                });
                cache.decoded += pin.bytes();
            }
            cache.tick = if n == 9 { u64::MAX } else { n as u64 };
            let tick = cache.tick;
            let old = cache.bytes();
            let cap = cache.entries.capacity();
            let victim = cache.lru_index().map_or(u32::MAX, |v| v as u32);
            case("pins", i);
            i += 1;
            for (file, offset) in [
                (0, 0),
                (0, 4096),
                (1, 2048),
                (6, 4096),
                (127, 4096),
                (256, 0),
            ] {
                let got = cache.position((file, offset));
                println!("\tif not sw_test_place(n: {n}, file: {file}, want: {}, offset: {offset}, hit: {}): return false",got.unwrap_or_else(|i|i),got.is_ok());
            }
            cache.insert((999, 111), pin.clone());
            println!("\treturn sw_test_pins(n: {n}, charge: {}, width: {}, cap: {cap}, tick: {tick}, old: {old}, size: {}, next: {}, count: {}, victim: {victim})",pin.bytes(),size_of::<Slot>(),cache.bytes(),cache.tick,cache.entries.len());
        }
    }
    let mut i = 0;
    for (count, key, size, apart) in [
        (0usize, 0, 0, 0),
        (1, 80, 40, 0),
        (1, 40, 80, 1),
        (1023, 500, 700, 1023),
        (1024, 500, 700, 1024),
    ] {
        let mut h = Held::default();
        h.rows.resize(count, Default::default());
        h.keys = key;
        h.bytes = size;
        h.apart = apart;
        for (limit, k, b) in [
            (0, 1, 2),
            (40, 0, 0),
            (80, 1, 1),
            (81, 1, 1),
            (100, 60, 20),
            (700, 0, 0),
            (1024, 1, 1),
        ] {
            for pointer in [true, false] {
                case("heldrange", i);
                i += 1;
                println!("\tif sw_held_full(held: {size}, keys: {key}, window: {limit}, unbounded: false)!={}: return false",h.full(limit));
                println!("\treturn sw_held_admit(empty: {}, held: {size}, keys: {key}, apart: {apart}, key: {k}, bytes: {b}, window: {limit}, pointer: {pointer}, unbounded: false)=={}",count==0,h.admits(k,b,pointer,limit));
            }
        }
    }
    windows();
    fences();
    chain::cases();
}
fn windows() {
    use super::{case, example, Fixture};
    let mut i = 0;
    for (offset, length) in [(0, 40), (7, 4136), (64, 8233), (4096, 12288), (4097, 19999)] {
        let mut native = example();
        let p = native.parts.as_mut().unwrap();
        let data = vec![7u8; (offset + length) as usize];
        let mut files = Fixture::new();
        files.bytes.borrow_mut().insert(9, data.clone());
        for (index, ahead, cached, resident) in [
            (0, true, false, false),
            (0, false, false, false),
            (8, false, true, false),
            (8, false, false, false),
            (8, false, true, true),
        ] {
            let mut w = Window {
                files: &mut files,
                parts: p,
                file: 9,
                offset,
                length,
                index_at: index,
                cached,
                resident: resident.then_some(&data[..length as usize]),
                ahead,
                suffix: None,
            };
            for (at, size) in [
                (length - 40, 40),
                (length - 20, 20),
                (0, 8),
                (0, 8),
                (length, 1),
            ] {
                let before = p.read.get();
                let suffix = w.suffix.is_some();
                let mut out = vec![0; size];
                let ok = w.read(9, at, &mut out).is_ok();
                let cost = p.read.get() - before;
                if ok {
                    assert!(out.iter().all(|&b| b == 7));
                }
                case("partwindow", i);
                i += 1;
                let start = suffix_from(offset, length);
                let held = length - start;
                println!("\tif sw_suffix_from(offset: {offset}, length: {length})!={start}: return false");
                println!("\tvar plan: FixedArray[u64,4]=fixed_new()");
                let args=format!("offset: {offset}, length: {length}, at: {at}, size: {size}, index: {index}, begin: {start}, held: {held}, resident: {resident}, ahead: {ahead}, suffix: {suffix}");
                println!("\tlet op=sw_window({args}, cached: {cached}, missed: false, edit plan: plan.as_mut_slice())");
                let code = if !ok {
                    0
                } else if resident {
                    1
                } else if !suffix && w.suffix.is_some() {
                    2
                } else if cached {
                    4
                } else if cost == 0 {
                    3
                } else {
                    5
                };
                println!("\tif op!={code}: return false");
                if code == 4 && cost != 0 {
                    println!("\tif sw_window({args}, cached: true, missed: true, edit plan: plan.as_mut_slice())!=5: return false");
                }
                match code {
                    1 => println!("\treturn plan[1]=={at}"),
                    2 => println!("\treturn {held}=={cost}"),
                    3 => println!("\treturn plan[1]=={}", at - start),
                    4 | 5 => println!(
                        "\treturn plan[0]=={} and plan[3]=={} and plan[2]=={}",
                        offset + at,
                        u32::from(cached),
                        if index == 0 {
                            0
                        } else if at < index {
                            4
                        } else {
                            3
                        }
                    ),
                    _ => println!("\treturn true"),
                }
            }
        }
    }
}
fn fences() {
    use super::case;
    let part = Part {
        first: vec![3],
        last: vec![6],
        ..Default::default()
    };
    for (i, key) in [1, 3, 4, 6, 8].into_iter().enumerate() {
        let data = [key];
        for (mode, b) in [
            Bound::Unbounded,
            Bound::Included(&data[..]),
            Bound::Excluded(&data[..]),
        ]
        .into_iter()
        .enumerate()
        {
            let (lo, hi) = clamp((b, b), &part);
            case("partbounds", i * 3 + mode);
            for (high, changed, fence) in [(false, lo != b, 3u8), (true, hi != b, 6)] {
                println!("\tif sw_part_clamp(key: {}, fence: {}, bounded: {}, high: {high})!={changed}: return false",crate::space::literal(&data),crate::space::literal(&[fence]),mode!=0);
            }
            println!(
                "\treturn sw_part_below(key: b\"\\x03\", lo: {}, lower: {mode})=={}",
                crate::space::literal(&data),
                below(b, &[3])
            );
        }
    }
}
