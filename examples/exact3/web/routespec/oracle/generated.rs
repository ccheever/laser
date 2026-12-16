// Generated cases kept as K replay vectors, per generator.
const CAPTURED: usize = 400;

// Fixed seed. Compose bounded bytecode for the stock Rust analyzer and K,
// including malformed tails. Only valid indices are used for table reads.
#[test]
fn routespec_generated() {
    let mut raw = contract::compile(
        "routes nav\n  home \"/\"\ncomponent App\n  view\n    text top(nav).url\n",
    )
    .unwrap();
    let mut seed = 1212u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as u32
    };
    // Lists and options of the router's Entry type (nested both ways),
    // each held by a slot, so typed loads, unwraps, maps and field reads
    // reach every element rule of the analyzer.
    {
        use exact_plan::{SlotsRow, TypeKind, TypesId, TypesRow};
        let entry = raw
            .types
            .iter()
            .position(|t| raw.str(t.name) == "Entry")
            .expect("router Entry type") as u32;
        let name = raw.types[entry as usize].name;
        let mut add = |raw: &mut exact_plan::Plan, kind, elem: u32| {
            raw.types.push(TypesRow {
                kind,
                elem: Some(TypesId(elem)),
                fields: Default::default(),
                name,
            });
            raw.types.len() as u32 - 1
        };
        let list = add(&mut raw, TypeKind::List, entry);
        let option = add(&mut raw, TypeKind::Option, entry);
        let list_option = add(&mut raw, TypeKind::List, option);
        let option_list = add(&mut raw, TypeKind::Option, list);
        if !raw.list_maxima.is_empty() {
            let n = raw.types.len();
            raw.list_maxima.resize(n, exact_plan::ListMaximaRow { maximum: 0 });
        }
        for ty in [entry, list, option, list_option, option_list] {
            let template = raw.slots[0].clone();
            raw.slots.push(SlotsRow { ty: TypesId(ty), ..template });
        }
    }
    let slots = raw.slots.len() as u32;
    let mut spans = Vec::new();
    let pool = raw.code.to_mut();
    for i in 0..1_000_000 {
        let start = pool.len();
        for _ in 0..next() % 9 {
            let which = next() % 27;
            match which {
                0 => pool.extend([33, next() as u8]),
                1 => pool.extend([33, (next() % 63) as u8]),
                2 => pool.extend([33, 16]),
                3 => pool.extend([9, 0, 0]),
                4 => pool.extend([37, 38, (next() % 3) as u8, 0]),
                5 => pool.extend([33, 19]),
                6 => pool.extend([33, 61]),
                7 => pool.extend([6, 0, 0, 0, 0]),
                8 => pool.extend([1, 1, 39]),
                9 => pool.extend([5, 32]),
                10 => pool.extend([12, (next() % 7) as u8, 0]),
                11 => pool.push(40),
                12 => pool.extend([13, 0, 0, 0, 0]),
                13 => pool.push((15 + next() % 14) as u8),
                14 => pool.extend([0, 0, 0, 0, 0, 0, 0, 0, 0]),
                15 => pool.extend([14, (next() % 8) as u8, 0, 0, 0]),
                16 => pool.extend([10, 0, 0, 11, 0, 0]),
                17 | 18 => {
                    let end = (pool.len() - start + 7) as u32;
                    pool.push(if which == 17 {
                        29 + (next() % 3) as u8
                    } else {
                        48 + (next() % 2) as u8
                    });
                    pool.extend(end.to_le_bytes());
                    pool.extend([33, (next() % 63) as u8]);
                }
                19 => pool.push(255),
                20 => pool.extend([46, (next() % 5) as u8, 0, 0, 0]),
                21 => pool.extend([35, 0, 0, 0, 0, (next() % 5) as u8, 0]),
                22 => pool.extend([41, 0, 0, 0, 0, 0, 0, 0, 0, (next() % 5) as u8, 0]),
                23 => pool.extend([48 + (next() % 2) as u8, 0, 0, 0, 0]),
                24 => {
                    pool.push(6);
                    pool.extend((next() % slots).to_le_bytes());
                }
                25 => pool.push([5, 32, 32][(next() % 3) as usize]),
                _ => pool.push(36),
            }
        }
        if next() % 3 == 0 {
            pool.extend([12, (next() % 6) as u8, 0]);
        }
        if next() % 7 == 0 && pool.len() > start {
            pool.pop();
        }
        if i < 256 {
            pool.truncate(start);
            pool.push(i as u8);
        }
        spans.push(Code {
            offset: start as u32,
            len: (pool.len() - start) as u32,
        });
    }
    let plan = Plan::new(&raw);
    let mut packet = inputs(&plan, Some((Code::default(), None)), false);
    let prefix = packet.0.len() - 28;
    for (i, c) in spans.iter().copied().enumerate() {
        packet.0.truncate(prefix);
        packet.row(40, 1, 0, 0, "", "", plan.code(c));
        let snapshot = i % 2 == 1;
        let got = routespec_ffi::web_url_inputs_read(&packet.0, snapshot as u8);
        let expected = match original_inputs::reads(&plan, c, snapshot) {
            None => 0,
            Some("query") => 1,
            Some("fragment") => 2,
            Some("url") => 3,
            Some("query or fragment") => 4,
            _ => unreachable!(),
        };
        assert_eq!(
            got,
            Ok(expected),
            "case {i} snapshot {snapshot}: {:?}",
            plan.code(c)
        );
        // A fixed prefix of the stream becomes K replay vectors, so the
        // mutation gate sees the same composed bytecode.
        if i < CAPTURED {
            save(11, Packet(packet.0.clone()), [snapshot as u8, expected as u8]);
        }
    }
    println!("{} generated URL bytecode inputs matched", spans.len());
}

#[test]
fn routespec_generated_links() {
    let mut raw = contract::compile(
        "routes nav\n  home \"/\"\ncomponent App\n  view\n    text top(nav).url\n",
    )
    .unwrap();
    let mut seed = 1212u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as u32
    };
    let pool = raw.code.to_mut();
    let mut spans = Vec::new();
    for i in 0..1_000_000 {
        let start = pool.len();
        for _ in 0..next() % 10 {
            match next() % 10 {
                0 => pool.extend([6, 0, 0, 0, 0]),
                1 => pool.extend([9, 0, 0]),
                2 => pool.extend([10, 1, 0]),
                3 => pool.extend([11, 0, 0]),
                4 => pool.extend([33, 19]),
                5 => pool.extend([33, 61]),
                6 => pool.extend([33, (next() % 63) as u8]),
                7 => pool.extend([1, (next() % 2) as u8]),
                8 => pool.push((15 + next() % 14) as u8),
                _ => pool.extend([0, 0, 0, 0, 0, 0, 0, 0, 0]),
            }
        }
        if i < 256 {
            pool.truncate(start);
            pool.push(i as u8);
        }
        spans.push(Code {
            offset: start as u32,
            len: (pool.len() - start) as u32,
        });
    }
    let plan = Plan::new(&raw);
    let mut packet = inputs(&plan, Some((Code::default(), None)), true);
    let prefix = packet.0.len() - 28;
    for (i, c) in spans.iter().copied().enumerate() {
        let expected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            original_inputs::link(&plan, c)
        }));
        packet.0.truncate(prefix);
        packet.row(40, i as u32 + 1, 2, 0, "", "", plan.code(c));
        let mut dst = [0; 4];
        let result = routespec_ffi::web_routespec_hrefs(&packet.0, &mut dst);
        assert_eq!(
            result,
            Ok(match expected {
                Ok(true) => 4,
                Ok(false) => 0,
                Err(_) => -4,
            }),
            "link {i} {:?}",
            plan.code(c)
        );
        if i < CAPTURED {
            let code = match expected {
                Ok(false) => 0,
                Ok(true) => 1,
                Err(_) => 2,
            };
            save(17, Packet(packet.0.clone()), [code]);
        }
        if matches!(expected, Ok(true)) {
            assert_eq!(
                u32::from_le_bytes(dst),
                i as u32,
                "link {i} {:?}",
                plan.code(c)
            );
        }
    }
    println!("{} generated shared hrefs matched", spans.len());
}
