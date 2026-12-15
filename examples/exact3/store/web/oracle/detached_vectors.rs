fn detached() {
    use super::{case, example, Fixture};
    use crate::space::literal;
    let mut i = 0;
    for start in [0, u64::MAX, 17, 1 << 63] {
        for delta in [i64::MIN, -18, -17, -1, 0, 1, 17, i64::MAX] {
            for at in 0..4 {
                let mut native = example();
                let p = native.parts.as_mut().unwrap();
                let values = at != 3;
                p.files.insert(
                    8,
                    RunFile {
                        number: 8,
                        values,
                        referenced: start,
                        ..Default::default()
                    },
                );
                let through = if at == 0 { None } else { Some(&[1u8][..]) };
                let key = if at == 2 { vec![2] } else { vec![1] };
                let status = match p.account(
                    &[Change {
                        key: key.clone(),
                        file: 8,
                        bytes: delta,
                    }],
                    through,
                ) {
                    Ok(()) => 0,
                    Err(Refusal::CannotRecover(s)) if s.contains("not of values") => 1,
                    Err(Refusal::CannotRecover(s)) if s.contains("below zero") => 2,
                    other => panic!("{other:?}"),
                };
                case("valueaccount", i);
                i += 1;
                println!("\tvar live: FixedArray[u64,1]=fixed_new()\n\tlive[0]={start}\n\tvar result: u32=0");
                println!(
                    "\tif sw_value_through(key: {}, boundary: {}, limited: {}, immediate: false):",
                    literal(&key),
                    literal(through.unwrap_or_default()),
                    through.is_some()
                );
                println!("\t\tresult=sw_value_account(edit live: live.as_mut_slice(), values: {values}, subtract: {}, bytes: {})",delta<0,delta.unsigned_abs());
                println!(
                    "\treturn result=={status} and live[0]=={}",
                    p.files[&8].referenced
                );
            }
        }
    }
    let mut i = 0;
    for form in [Form::Log, Form::Pointer, Form::Inline] {
        for size in [None, Some(0), Some(1), Some(1023), Some(1024), Some(4096)] {
            let mut native = example();
            let p = native.parts.as_mut().unwrap();
            let mut files = Fixture::new();
            p.files.insert(
                9,
                RunFile {
                    number: 9,
                    values: true,
                    end: 4096,
                    ..Default::default()
                },
            );
            p.streams[3].open = Some(9);
            let mut out = p.appends(0, 100);
            out.apart = Some(Box::new(p.appends(3, 100)));
            let mut changes = vec![];
            let (_, pointer) = p
                .apart(
                    &mut files,
                    &mut out,
                    b"key",
                    size.map(|n| vec![1; n]),
                    form,
                    &mut changes,
                )
                .unwrap();
            let op = if !changes.is_empty() {
                2
            } else {
                pointer as u32
            };
            case("valueapart", i);
            i += 1;
            println!("\treturn sw_value_form(present: {}, log: {}, pointer: {}, bytes: {}, threshold: {APART}, never: false)=={op}",size.is_some(),form==Form::Log,form==Form::Pointer,size.unwrap_or(0));
        }
    }
    let mut i = 0;
    let mut b = vec![0; 4096];
    b.extend(1u8..=24);
    let mut host = Fixture::new();
    host.bytes.borrow_mut().insert(9, b.clone());
    let mut native = example();
    let p = native.parts.as_mut().unwrap();
    p.files.insert(
        9,
        RunFile {
            number: 9,
            values: true,
            end: 16384,
            ..Default::default()
        },
    );
    p.checked.borrow_mut().insert(9);
    p.lengths.borrow_mut().insert(9, 16384);
    let blocks = (0..6)
        .map(|id| {
            let at = 4096 + id * 4;
            Pointer {
                file: 9,
                offset: at as u64,
                length: 4,
                checksum: checksum(&[&b[at..at + 4]]),
            }
            .encode()
        })
        .collect::<Vec<_>>();
    for n in 1..=6 {
        let pointers = blocks[..n]
            .iter()
            .rev()
            .map(Vec::as_slice)
            .collect::<Vec<_>>();
        for fault in [0, 6, 7] {
            host.fail.set(fault);
            host.scatters.borrow_mut().clear();
            host.singles.borrow_mut().clear();
            let result = p.values(&mut host, &pointers, n > 1);
            let scatters = host.scatters.borrow();
            assert_eq!(scatters.as_slice(), &[n]);
            let single = host.singles.borrow();
            let expected = match result {
                Ok(values) => {
                    assert_eq!(values.len(), n);
                    for (id, v) in values.iter().rev().enumerate() {
                        assert_eq!(v.as_slice(), &b[4096 + id * 4..4100 + id * 4]);
                    }
                    if single.is_empty() {
                        0
                    } else {
                        assert_eq!(single.len(), n);
                        1
                    }
                }
                Err(Refusal::CannotRecover(_)) => 2,
                Err(Refusal::HostFailure(_)) => 3,
                _ => unreachable!(),
            };
            let code = match fault {
                6 => 1,
                7 => 2,
                _ => 0,
            };
            case("valuegather", i);
            i += 1;
            println!("\tvar outcomes: FixedArray[u32,1]=fixed_new()\n\toutcomes[0]=sw_value_outcome(code: {code}, count: {n}, retries: false, trusts: false, immediate: false)");
            println!(
                "\tif sw_value_span(first: 0, count: {n}, size: {n})!={}: return false",
                scatters[0]
            );
            println!("\treturn sw_value_resolve(outcomes: outcomes.as_slice(), extent: 0)=={expected} and sw_value_resolve(outcomes: outcomes.as_slice(), extent: SW_NONE)==1");
        }
        host.fail.set(0);
        let mut g = p.plan_reads(&pointers, None);
        case("valueborrow", n);
        println!(
            "\tvar left: FixedArray[u32,1]=fixed_new()\n\tleft[0]={}",
            g.left[0]
        );
        for (at, pointer) in pointers.iter().enumerate() {
            let before = p.read.get();
            let got = p.resolve(&mut host, &mut g, at, pointer).unwrap();
            let op = if matches!(got, Got::Owned(_)) {
                0
            } else if before == p.read.get() {
                2
            } else {
                1
            };
            let v = got.as_slice();
            let expected = Pointer::decode(pointer).unwrap().checksum;
            let good = p.check_value(v, expected).is_ok();
            let bad = p.check_value(v, expected ^ 1).is_ok();
            println!(
                "\tif sw_value_route(count: {n}, unread: {}, short: false)!={op}: return false",
                at == 0
            );
            println!("\tif sw_value_valid(expected: {expected}, actual: {}, unchecked: false)!={good}: return false",checksum(&[v]));
            println!("\tif sw_value_valid(expected: {}, actual: {}, unchecked: false)!={bad}: return false",expected^1,checksum(&[v]));
            if op != 0 {
                println!("\tif sw_value_lend(edit left: left.as_mut_slice(), extent: 0)!={}: return false",g.spent.map_or(0,|i|i+1));
            }
            println!("\tif left[0]!={}: return false", g.left[0]);
        }
        println!("\treturn true");
    }
    for (i, window) in [
        None,
        Some(0),
        Some(6),
        Some(7),
        Some(9),
        Some(10),
        Some(12),
        Some(24),
        Some(10000),
    ]
    .into_iter()
    .enumerate()
    {
        let pointers = [blocks[0].as_slice(), blocks[2].as_slice()];
        let g = p.plan_reads(&pointers, window);
        case("valuejoins", i);
        println!("\tvar limits: FixedArray[u64,2]=fixed_new()\n\tvar input: FixedArray[u64,8]=fixed_new()\n\tvar order: FixedArray[u32,2]=fixed_new()\n\tvar ext: FixedArray[u64,8]=fixed_new()\n\tvar places: FixedArray[u64,4]=fixed_new()");
        println!("\tlet joined=sw_value_limits(window: {}, scan: {}, alone: false, tight: false, uncharged: false, edit limits: limits.as_mut_slice())",window.unwrap_or(0),window.is_some());
        println!("\tfor j in 0..<2:\n\t\tinput[j*4]=9\n\t\tinput[j*4+1]=4096+as_u64(j)*8\n\t\tinput[j*4+2]=4\n\t\tinput[j*4+3]=16384");
        println!("\treturn sw_detached_plan(p: input.as_slice(), edit order: order.as_mut_slice(), edit ext: ext.as_mut_slice(), edit places: places.as_mut_slice(), joined: joined, gap: limits[0], total: limits[1])=={}",g.extents.len());
    }
}
