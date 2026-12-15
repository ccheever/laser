pub(super) fn cases() {
    charges();
    placements();
    child_validation();
    level_cases();
    pooling();
    use super::case;
    use crate::space::literal;
    let store = 0xdeadbeef00112233_9876543210abcdefu128;
    let mut i = 0;
    for level in [0u8, 1, 8] {
        let most = if level == 0 { LEAF } else { INNER };
        let item = |j: usize| {
            let number = 7 + j as u32 * 3;
            if level == 0 {
                Item::File(RunFile {
                    number,
                    id: 123456789012 + number as u64,
                    end: 345678910000 + number as u64,
                    values: j % 2 == 0,
                    referenced: 12345678901 + number as u64,
                })
            } else {
                Item::Child {
                    first: number,
                    at: Ref {
                        file: 133 + number,
                        offset: 4567890000 + number as u64,
                        checksum: 77 + number,
                    },
                }
            }
        };
        for n in [
            0,
            1,
            2,
            most / 4 - 1,
            most / 4,
            most,
            most + 1,
            2 * most,
            2 * most + 1,
            4 * most + 10,
        ] {
            let mut items = (0..n).map(item).collect();
            let mut pages = vec![];
            pack(&mut items, &mut pages, level, store, most, &mut |_| {
                Ok((1, 4096))
            })
            .unwrap();
            let size = pages.first().map_or(0, |p| p.items.len());
            let old = Page {
                at: Ref {
                    file: 2,
                    offset: 4096,
                    checksum: 11,
                },
                items: (n..n + most).map(item).collect(),
            };
            let items = (0..n + most).map(item).collect();
            let left = Page {
                at: Ref {
                    file: 3,
                    offset: 8192,
                    checksum: 11,
                },
                items: vec![],
            };
            let regrouped = regroup(&[left, old], items, level, store, &|_| false, &mut |_| {
                Ok((1, 4096))
            })
            .unwrap();
            let small = regrouped.iter().all(|p| p.at.file != 2);
            case("filelistpack", i);
            i += 1;
            println!("\treturn sw_list_pack(level: {level}, count: {n})=={size} and sw_list_small(level: {level}, count: {n})=={small}");
        }
        for (n, fault) in [
            (0, 0),
            (1, 0),
            (2, 0),
            (most, 0),
            (3, 1),
            (3, 2),
            (3, 3),
            (3, 4),
            (3, 5),
            (3, 6),
            (3, 7),
            (3, 8),
            (3, 9),
            (3, 10),
            (3, 11),
        ] {
            let items = (0..n).map(item).collect::<Vec<_>>();
            let mut b = encode(level, &items, store);
            let name = if fault == 1 {
                store + 1
            } else if fault == 11 {
                store + (1u128 << 64)
            } else {
                store
            };
            let mut saved = 0;
            match fault {
                2 => b[0] ^= 1,
                3 => b[1] = 1,
                4 => b[2] = 255,
                5 => b[4091] = 1,
                6 | 7 => {
                    let pos = 20 + if level == 0 { LEAF_ENTRY } else { INNER_ENTRY };
                    b[pos] = if fault == 6 { 7 } else { 6 };
                }
                _ => (),
            }
            if (2..=7).contains(&fault) {
                let sum = checksum(&[&b[..4092]]);
                b[4092..].copy_from_slice(&sum.to_le_bytes());
            }
            let mut sum = u32::from_le_bytes(b[4092..].try_into().unwrap());
            if fault == 8 {
                sum ^= 1;
            }
            if fault == 9 {
                b[24] ^= 1;
            }
            if fault == 10 {
                b.truncate(4095);
            }
            let at = Ref {
                file: 1,
                offset: 4096,
                checksum: sum,
            };
            let got = decode(&b, at, level, name, Trust::Sound);
            if let Ok(out) = got {
                assert_eq!(out, items);
                saved = out.len();
            }
            case("filelistpage", i);
            i += 1;
            let data = if fault == 0 {
                literal(&b[..20 + n * if level == 0 { LEAF_ENTRY } else { INNER_ENTRY }])
            } else {
                literal(&b[..128])
            };
            println!("\treturn sw_test_list_page(prefix: {data}, level: {level}, count: {n}, lo: {}, hi: {}, sum: {sum}, fault: {fault}, want: {saved})",name as u64,(name>>64) as u64);
        }
    }
    for (i, (end, values)) in [
        (0, false),
        (4096, true),
        (8_000_000_000, false),
        (u64::MAX >> 1, true),
    ]
    .into_iter()
    .enumerate()
    {
        let f = RunFile {
            end,
            values,
            ..Default::default()
        };
        let stated = f.stated_end();
        let other = RunFile::stated(0, 0, stated, 0);
        case("filelistkind", i);
        println!("\treturn sw_file_stated(end: {end}, values: {values})=={stated} and sw_file_end(stated: {stated})=={} and sw_file_kind(stated: {stated})=={}",other.end,other.values);
    }
}

fn file(i: u32) -> RunFile {
    RunFile {
        number: i * 2 + 9,
        id: u64::from(i) + 1,
        end: 8192,
        referenced: 8128,
        values: false,
    }
}

fn placements() {
    use super::{case, example, Fixture};
    let mut i = 0;
    for n in [8, 136, 137, 150, 300] {
        for prior in [0, n / 2] {
            for remove in [false, true] {
                let mut native = example();
                let p = native.parts.as_mut().unwrap();
                for j in 0..n {
                    let f = file(j);
                    p.files.insert(f.number, f);
                }
                p.streams[0].open = Some(9);
                p.streams[2].open = Some(11);
                let mut old = (2..2 + prior).map(file).collect::<Vec<_>>();
                let previous = old.clone();
                p.listed = rebuild(
                    &Tree::default(),
                    std::mem::take(&mut old),
                    p.store,
                    &|_| false,
                    &mut |_| Ok((9, 4096)),
                )
                .unwrap();
                let dead = if remove { vec![13, 17, 29] } else { vec![] };
                let mut appends = p.appends(0, 2000);
                let mut fixture = Fixture::new();
                let tree = p.relist(&mut fixture, &mut appends, &dead).unwrap();
                case("placement", i);
                i += 1;
                println!("\tvar files: FixedArray[u32,300]=fixed_new()\n\tvar before: FixedArray[u32,150]=fixed_new()\n\tvar dead: FixedArray[u32,3]=fixed_new()\n\tvar open: FixedArray[u64,4]=fixed_new()\n\tvar chosen: FixedArray[u32,300]=fixed_new()");
                println!(
                    "\tfor j in 0..<{n}: files[j]=9+j*2\n\tfor j in 0..<{}: before[j]=13+j*2",
                    previous.len()
                );
                for (j, id) in dead.iter().enumerate() {
                    println!("\tdead[{j}]={id}");
                }
                for (j, s) in p.streams.iter().enumerate() {
                    println!("\topen[{j}]={}", s.open.map_or(u64::MAX, u64::from));
                }
                println!("\tif sw_list_select(files: files.as_slice().take({n}), before: before.as_slice().take({prior}), dead: dead.as_slice().take({}), open: open.as_slice(), capacity: 0, only: false, edit chosen: chosen.as_mut_slice())!={}: return false",dead.len(),tree.count);
                for (j, f) in tree.files().enumerate() {
                    println!("\tif files[chosen[{j}]]!={}: return false", f.number);
                }
                println!("\treturn sw_list_moving(dead: dead.as_slice().take({}), emptying: 41, file: 13, whole: false)=={remove} and sw_list_moving(dead: dead.as_slice().take({}), emptying: 41, file: 41, whole: false)",dead.len(),dead.len());
            }
        }
    }
}

fn level_cases() {
    use super::case;
    use crate::space::literal;
    let mut i = 0;
    for n in [1, 2, 145, 146, 300, 600] {
        let mut pages = vec![];
        let mut offset = 0;
        let old = rebuild(
            &Tree::default(),
            (0..n).map(file).collect(),
            123,
            &|_| false,
            &mut |bytes| {
                pages.push(bytes.to_vec());
                offset += 4096;
                Ok((10, offset))
            },
        )
        .unwrap();
        let root = old.root.unwrap();
        for bad in [false, true] {
            let count = n + u32::from(bad);
            let mut requests = vec![];
            let result = read(root, count, 123, Trust::Sound, &mut |at| {
                let j = at.offset as usize / 4096 - 1;
                if at != root {
                    requests.push(j as u8);
                }
                Ok(pages[j].clone())
            });
            case("listwalk", i);
            i += 1;
            let width = old.levels[0][0].items.len();
            println!(
                "\tvar keys: FixedArray[u32,600]=fixed_new()\n\tfor j in 0..<{n}: keys[j]=9+j*2"
            );
            println!("\tlet listed=keys.as_slice().take({n})");
            println!(
                "\tif sw_list_order(files: listed, count: {count})!={}: return false",
                result.is_ok()
            );
            let level = old.levels.len() - 1;
            println!(
                "\tif sw_list_top(page: {})!={level}: return false",
                literal(&pages.last().unwrap()[..1])
            );
            println!(
                "\tif not sw_test_levels(level: {level}, entries: {}, order: {}): return false",
                old.levels[0].len(),
                literal(&requests)
            );
            for target in [
                0,
                8,
                9,
                10,
                11,
                245,
                299,
                301,
                303,
                305,
                2 * n + 7,
                2 * n + 9,
                u32::MAX,
            ] {
                println!("\tif sw_test_list_members(keys: listed, file: {target}, width: {width})!={}: return false",old.holds(target));
            }
            println!(
                "\treturn sw_list_parent(level: 0, pages: {})=={level}",
                old.levels[0].len()
            );
        }
    }
}

fn pooling() {
    use super::case;
    let mut i = 0;
    for n in [0u32, 1, 35, 36, 37, 145] {
        for changed in [false, true] {
            for moving in [false, true] {
                let page = |a: u32, b: u32, id| Page {
                    at: Ref {
                        file: id,
                        offset: 4096,
                        checksum: 11,
                    },
                    items: (a..b).map(|j| Item::File(file(j))).collect(),
                };
                let old = [page(0, 40, 2), page(40, 80, 3)];
                let mut items = (0..40 + n).map(|j| Item::File(file(j))).collect::<Vec<_>>();
                if changed {
                    items[0] = Item::File(RunFile { id: 999, ..file(0) });
                }
                let mut queries = vec![];
                let q = std::cell::RefCell::new(&mut queries);
                let pages = regroup(
                    &old,
                    items,
                    0,
                    123,
                    &|id| {
                        q.borrow_mut().push(id);
                        moving
                    },
                    &mut |_| Ok((1, 4096)),
                )
                .unwrap();
                let keep = pages.iter().any(|p| p.at.file == 2);
                case("listpool", i);
                i += 1;
                println!("\tvar c: FixedArray[u32,3]=fixed_new()\n\tvar keys: FixedArray[u32,200]=fixed_new()\n\tfor j in 0..<{}: keys[j]=9+j*2",40+n);
                println!("\tlet listed=keys.as_slice().take({})", 40 + n);
                println!("\tlet end=sw_list_span(keys: listed, start: 0, bounded: true, below: 89)\n\tif end!=40: return false");
                println!("\tvar op=sw_list_regroup(edit c: c.as_mut_slice(), level: 0, stop: end, same: {}, replied: false, moving: false, done: false)",!changed);
                println!("\tif (op==1)!={}: return false", queries.contains(&2));
                println!("\tif op==1: op=sw_list_regroup(edit c: c.as_mut_slice(), level: 0, stop: end, same: true, replied: true, moving: {moving}, done: false)");
                println!("\tlet last=sw_list_span(keys: listed, start: end, bounded: false, below: 0)\n\tif last!={}: return false",40+n);
                println!("\tif sw_list_regroup(edit c: c.as_mut_slice(), level: 0, stop: last, same: false, replied: false, moving: false, done: false)!=0: return false");
                println!("\tlet absorb=sw_list_regroup(edit c: c.as_mut_slice(), level: 0, stop: last, same: false, replied: false, moving: false, done: true)==3");
                println!(
                    "\treturn (op==2 and not absorb)=={keep} and c[0]=={}",
                    if keep { 40 } else { 0 }
                );
            }
        }
    }
}

fn child_validation() {
    use super::{case, example};
    for (i, key) in [9, 10, 8, u32::MAX].into_iter().enumerate() {
        let leaf = encode(0, &[Item::File(file(0))], 123);
        let location = |b: &[u8], offset| Ref {
            file: 9,
            offset,
            checksum: u32::from_le_bytes(b[PAGE - 4..].try_into().unwrap()),
        };
        let child = location(&leaf, 4096);
        let upper = encode(
            1,
            &[Item::Child {
                first: key,
                at: child,
            }],
            123,
        );
        let root = location(&upper, 8192);
        let result = read(root, 1, 123, Trust::Sound, &mut |at| {
            Ok(if at == root {
                upper.clone()
            } else {
                leaf.clone()
            })
        });
        case("childkey", i);
        println!(
            "\treturn sw_list_first(needed: {key}, seen: 9, child: true)=={}",
            result.is_ok()
        );
    }
    let mut store = example();
    let parts = store.parts.as_mut().unwrap();
    let live = file(0);
    for (i, n) in [0, 1, 2, 6, 1, 0].into_iter().enumerate() {
        let mut offset = 0;
        let tree = rebuild(
            &Tree::default(),
            (0..n * 145).map(file).collect(),
            123,
            &|_| false,
            &mut |_| {
                offset += 4096;
                Ok((9, offset))
            },
        )
        .unwrap();
        let pages = tree.pages().count();
        parts.listed(tree);
        case("listlive", i);
        println!(
            "\treturn sw_list_live(referenced: {}, listed: {})=={}",
            live.referenced,
            pages * 4096,
            parts.live(&live)
        );
    }
}

fn charges() {
    use super::{case, example, Fixture};
    let mut store = example();
    let p = store.parts.as_mut().unwrap();
    let mut files = Fixture::new();
    for (i, n) in [0, 1, 128, 255, 992, 1400, 2700].into_iter().enumerate() {
        let mut serial = 0u64;
        let tree = rebuild(
            &Tree::default(),
            (0..n).map(file).collect(),
            123,
            &|_| false,
            &mut |_| {
                serial += 1;
                Ok((9 + 2 * (serial % 7) as u32, 4096 * serial))
            },
        )
        .unwrap();
        case("listledger", i);
        println!("\tvar state: FixedArray[u32,3]=fixed_new()\n\tvar pins: FixedArray[u64,32]=fixed_new()\n\tvar bytes: FixedArray[u64,8]=fixed_new()");
        for pass in 0..2 {
            println!("\tif not sw_list_reset(edit state: state.as_mut_slice(), edit pins: pins.as_mut_slice(), edit bytes: bytes.as_mut_slice()): return false");
            let next = if pass == 0 {
                tree.clone()
            } else {
                Tree::default()
            };
            for at in next.pages() {
                println!("\tif not sw_list_account(edit state: state.as_mut_slice(), edit pins: pins.as_mut_slice(), edit bytes: bytes.as_mut_slice(), file: {}): return false",at.file);
            }
            p.listed(next);
            for f in (0..8).map(file) {
                println!("\tif sw_list_charge(state: state.as_slice(), pins: pins.as_slice(), bytes: bytes.as_slice(), file: {}, referenced: {})!={}: return false",f.number,f.referenced,p.live(&f));
            }
            println!("\tif state[1]!={}: return false", p.list_bytes.len());
        }
        println!("\treturn bytes[0]==0 and pins[3]==0");
    }
    for i in 0..7 {
        let a = file(0);
        let mut b = a;
        match i {
            1 => b.number += 1,
            2 => b.id += 1,
            3 => b.end += 1,
            4 => b.referenced -= 1,
            5 => b.values = true,
            _ => (),
        }
        case("listfields", i);
        println!("\tvar a: FixedArray[u64,5]=fixed_new()\n\tvar b: FixedArray[u64,5]=fixed_new()");
        for (f, v) in [(a, "a"), (b, "b")] {
            println!(
                "\t{v}[0]={}\n\t{v}[1]={}\n\t{v}[2]={}\n\t{v}[3]={}\n\t{v}[4]={}",
                f.number, f.id, f.end, f.referenced, f.values as u64
            );
        }
        let left = [Item::File(a)];
        let right = [Item::File(b)];
        let len = usize::from(i != 6);
        println!(
            "\treturn sw_list_same(left: a.as_slice(), right: b.as_slice().take({}))=={}",
            len * 5,
            left[..] == right[..len]
        );
    }
    for i in 0..5 {
        let mut tree = rebuild(
            &Tree::default(),
            vec![file(0)],
            123,
            &|_| false,
            &mut |_| Ok((9, 4096)),
        )
        .unwrap();
        let new = tree.root.unwrap();
        let mut old = new;
        match i {
            0 => (),
            1 => old.file = 10,
            2 => old.offset += 4096,
            _ => old.checksum ^= 1,
        }
        let mut before = tree.clone();
        before.root = Some(old);
        p.listed(before);
        files.bytes.borrow_mut().insert(old.file, vec![0; 16384]);
        p.files.clear();
        if i != 4 {
            p.files.insert(
                old.file,
                RunFile {
                    number: old.file,
                    ..file(0)
                },
            );
        }
        let mut out = p.appends(0, 100);
        p.in_place(&mut files, &mut out, &mut tree).unwrap();
        case("listreplace", i);
        println!("\tvar a: FixedArray[u64,3]=fixed_new()\n\tvar b: FixedArray[u64,3]=fixed_new()");
        for (r, v) in [(old, "a"), (new, "b")] {
            println!(
                "\t{v}[0]={}\n\t{v}[1]={}\n\t{v}[2]={}",
                r.file, r.offset, r.checksum
            );
        }
        println!(
            "\treturn sw_list_replace(old: a.as_slice(), fresh: b.as_slice(), exists: {})=={}",
            i != 4,
            !out.touched.is_empty()
        );
    }
}
