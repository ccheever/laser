pub(super) fn cases() {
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
