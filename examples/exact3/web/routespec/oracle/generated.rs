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
    typed_slots(&mut raw);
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

// Lists and options of the router's Entry type (nested both ways), each
// held by a slot, so typed loads, unwraps, maps and field reads reach
// every element rule of the analyzer.
fn typed_slots(raw: &mut exact_plan::Plan) {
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
    let list = add(raw, TypeKind::List, entry);
    let option = add(raw, TypeKind::Option, entry);
    let list_option = add(raw, TypeKind::List, option);
    let option_list = add(raw, TypeKind::Option, list);
    if !raw.list_maxima.is_empty() {
        let n = raw.types.len();
        raw.list_maxima.resize(n, exact_plan::ListMaximaRow { maximum: 0 });
    }
    for ty in [entry, list, option, list_option, option_list] {
        let template = raw.slots[0].clone();
        raw.slots.push(SlotsRow { ty: TypesId(ty), ..template });
    }
}

// Every typed access chain: a load (each slot, or top(nav) through Call
// 16) and up to three steps among Unwrap, Some, the element and list
// calls the analyzer models, field reads 0 to 5, and Map or Filter whose
// callback reads a field of its item. All are compared with Rust at both
// snapshot values; chains of up to two steps are kept as vectors.
#[test]
fn routespec_typed_paths() {
    let mut raw = contract::compile(
        "routes nav\n  home \"/\"\ncomponent App\n  view\n    text top(nav).url\n",
    )
    .unwrap();
    typed_slots(&mut raw);
    let mut loads: Vec<Vec<u8>> = (0..raw.slots.len() as u32)
        .map(|s| {
            let mut v = vec![6];
            v.extend(s.to_le_bytes());
            v
        })
        .collect();
    loads.push(vec![33, 16]);
    // Known values of every type (Record), a NonEntry constant (Number)
    // and an Unknown parameter (LoadParam).
    for t in 0..raw.types.len() as u32 {
        let fields = raw.types[t as usize].fields.len as usize;
        let mut v = vec![0u8; 9 * fields];
        for f in 0..fields {
            v[9 * f] = 0;
        }
        v.push(13);
        v.extend(t.to_le_bytes());
        loads.push(v);
    }
    loads.push(vec![0, 0, 0, 0, 0, 0, 0, 0, 0]);
    loads.push(vec![9, 0, 0]);
    let mut steps: Vec<Vec<u8>> = vec![vec![32], vec![5]];
    for call in [24, 33, 36, 39, 55, 15, 26] {
        steps.push(vec![33, call]);
    }
    for k in 0..6 {
        steps.push(vec![12, k, 0]);
    }
    // Map (48) and Filter (49) with a callback reading field k of the
    // item: the target is patched to the callback's end once placed.
    for k in [1u8, 2, 5] {
        for op in [48, 49] {
            steps.push(vec![op, 0xff, 0xff, 0xff, 0xff, 38, 0, 0, 12, k, 0]);
        }
    }
    // The callback's second local is the item's index (a number).
    for k in [2u8, 5] {
        steps.push(vec![48, 0xff, 0xff, 0xff, 0xff, 38, 1, 0, 12, k, 0]);
    }
    let original_loads = raw.slots.len() + 1;
    let mut programs: Vec<(Vec<u8>, usize, bool)> = Vec::new();
    let mut chain = |prefix: &[usize], load: &Vec<u8>, original: bool| {
        let mut code = load.clone();
        for &i in prefix {
            let at = code.len();
            code.extend(&steps[i]);
            if steps[i][0] >= 48 && steps[i].len() == 11 {
                let end = (code.len()) as u32;
                code[at + 1..at + 5].copy_from_slice(&end.to_le_bytes());
            }
        }
        programs.push((code, prefix.len(), original));
    };
    let n = steps.len();
    for (l, load) in loads.iter().enumerate() {
        let original = l < original_loads;
        chain(&[], load, original);
        for a in 0..n {
            chain(&[a], load, original);
            for b in 0..n {
                chain(&[a, b], load, original);
                for c in 0..n {
                    chain(&[a, b, c], load, original);
                }
            }
        }
    }
    let pool = raw.code.to_mut();
    let spans: Vec<Code> = programs
        .iter()
        .map(|(code, _, _)| {
            let offset = pool.len() as u32;
            pool.extend(code);
            Code { offset, len: code.len() as u32 }
        })
        .collect();
    let plan = Plan::new(&raw);
    let mut packet = inputs(&plan, Some((Code::default(), None)), false);
    let prefix = packet.0.len() - 28;
    let mut kept = 0;
    for (i, (c, (_, steps, original))) in spans.iter().copied().zip(&programs).enumerate() {
        packet.0.truncate(prefix);
        packet.row(40, 1, 0, 0, "", "", plan.code(c));
        for snapshot in [false, true] {
            let expected = match original_inputs::reads(&plan, c, snapshot) {
                None => 0,
                Some("query") => 1,
                Some("fragment") => 2,
                Some("url") => 3,
                Some("query or fragment") => 4,
                _ => unreachable!(),
            };
            let got = routespec_ffi::web_url_inputs_read(&packet.0, snapshot as u8);
            assert_eq!(got, Ok(expected), "typed path {i} snapshot {snapshot}: {:?}", plan.code(c));
            // Kept as vectors: single steps; two steps from a slot or
            // top(nav); any chain whose answer is a definite url or
            // fragment read; snapshot true for single steps from a slot.
            let definite = expected == 2 || expected == 3;
            let keep = if snapshot {
                *original && *steps <= 1
            } else {
                *steps <= 1
                    || (*steps == 2 && (*original || (expected != 0 && i % 3 == 0)))
                    || (definite && i % 4 == 0)
            };
            if keep {
                save(11, Packet(packet.0.clone()), [snapshot as u8, expected as u8]);
                kept += 1;
            }
        }
    }
    println!("{} typed URL paths matched, {kept} kept", 2 * spans.len());
}

// Stack discipline of every opcode and every Stdlib call: an Entry is
// loaded, k numbers pushed, the instruction run, m values popped, and
// the Entry's url field read. Whether Rust reports the url read depends
// on exactly how many values the instruction pops and pushes. Operand
// widths come from the plan crate's format table in the copied tree.
#[test]
fn routespec_stack_discipline() {
    let mut raw = contract::compile(
        "routes nav\n  home \"/\"\ncomponent App\n  view\n    text top(nav).url\n",
    )
    .unwrap();
    typed_slots(&mut raw);
    let entry_slot = raw.slots.len() as u32 - 5;
    let entry = raw.slots[entry_slot as usize].ty;
    let fields = raw.types[entry.0 as usize].fields;
    let url = (0..fields.len)
        .find(|&i| raw.str(raw.fields[(fields.start + i) as usize].name) == "url")
        .expect("Entry.url") as u16;
    let format: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string("../plan/tables/format.json").unwrap()).unwrap();
    let width = |kind: &str| match kind {
        "f64" => 8,
        "u8" | "enum:Stdlib" => 1,
        "u16" => 2,
        _ => 4,
    };
    // Index operands must name an existing row: Rust indexes its tables
    // directly. Opcodes whose table is empty in this plan are skipped.
    let rows_of = |kind: &str| match kind {
        "idx:slots" => raw.slots.len(),
        "idx:types" => raw.types.len(),
        "idx:derives" => raw.derives.len(),
        "idx:resources" => raw.resources.len(),
        "idx:mutations" => raw.mutations.len(),
        _ => usize::MAX,
    };
    let mut middles: Vec<Vec<u8>> = Vec::new();
    for (op, spec) in format["opcodes"].as_array().unwrap().iter().enumerate() {
        if spec["operands"]
            .as_array()
            .unwrap()
            .iter()
            .any(|k| rows_of(k.as_str().unwrap()) < 2)
        {
            continue;
        }
        let operands: Vec<usize> = spec["operands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| width(k.as_str().unwrap()))
            .collect();
        let values: Vec<u8> = if op == 33 { (0..=70).collect() } else { vec![0, 1] };
        for v in values {
            let mut ins = vec![op as u8];
            for (i, w) in operands.iter().enumerate() {
                let mut bytes = vec![0u8; *w];
                if i == 0 && *w > 0 && *w < 8 {
                    bytes[0] = v;
                }
                ins.extend(bytes);
            }
            middles.push(ins);
            if operands.is_empty() {
                break;
            }
        }
    }
    let mut programs = Vec::new();
    for middle in &middles {
        for pushes in 0..4 {
            for pops in 0..3 {
                let mut code = vec![6];
                code.extend(entry_slot.to_le_bytes());
                for _ in 0..pushes {
                    code.extend([0, 0, 0, 0, 0, 0, 0, 0, 0]);
                }
                code.extend(middle);
                for _ in 0..pops {
                    code.push(36);
                }
                code.extend([12]);
                code.extend(url.to_le_bytes());
                programs.push(code);
            }
        }
    }
    let pool = raw.code.to_mut();
    let spans: Vec<Code> = programs
        .iter()
        .map(|code| {
            let offset = pool.len() as u32;
            pool.extend(code);
            Code { offset, len: code.len() as u32 }
        })
        .collect();
    let plan = Plan::new(&raw);
    let mut packet = inputs(&plan, Some((Code::default(), None)), false);
    let prefix = packet.0.len() - 28;
    for (i, c) in spans.iter().copied().enumerate() {
        packet.0.truncate(prefix);
        packet.row(40, 1, 0, 0, "", "", plan.code(c));
        for snapshot in [false, true] {
            let expected = match original_inputs::reads(&plan, c, snapshot) {
                None => 0,
                Some("query") => 1,
                Some("fragment") => 2,
                Some("url") => 3,
                Some("query or fragment") => 4,
                _ => unreachable!(),
            };
            let got = routespec_ffi::web_url_inputs_read(&packet.0, snapshot as u8);
            assert_eq!(got, Ok(expected), "stack probe {i} snapshot {snapshot}: {:?}", plan.code(c));
            if !snapshot {
                save(11, Packet(packet.0.clone()), [0, expected as u8]);
            }
        }
    }
    println!("{} stack discipline probes matched", 2 * spans.len());
}
