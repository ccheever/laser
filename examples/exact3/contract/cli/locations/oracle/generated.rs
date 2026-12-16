//! Generated public-API differential. Rust is linked from the untouched workspace.
mod cost_cases;
use contract::SourceMap;
use sha2::{Digest, Sha256};
#[allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("LOC_WORK"), "/abi/loc.rs"));
}

fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}
fn frame(dst: &mut Vec<u8>, s: &[u8]) {
    dst.extend_from_slice(&(s.len() as u32).to_le_bytes());
    dst.extend_from_slice(s);
}
fn row(dst: &mut Vec<u8>, tag: u8, id: u64, path: &[u8], fields: [u32; 6]) {
    dst.push(tag);
    dst.extend_from_slice(&id.to_le_bytes());
    frame(dst, path);
    for v in fields {
        dst.extend_from_slice(&v.to_le_bytes())
    }
}
fn sign(dst: &mut Vec<u8>) {
    let hash = Sha256::digest(&dst);
    dst.extend_from_slice(&hash);
}
fn read(bytes: &[u8], plan: &[u8], query: &str, line: u32, col: u32) -> i64 {
    let stock = SourceMap::read_development_table(bytes, plan);
    let mut ix = [0; 16];
    let n = k::cli_source_map_read_development_table(bytes, plan, &mut ix).unwrap();
    let mut published = [0; 16];
    let mut rows = [0; 160];
    let mut digest = [0; 32];
    let mut revision = [0; 73];
    let count = k::cli_loc_table(
        bytes,
        plan,
        &mut published,
        &mut rows,
        &mut digest,
        &mut revision,
    )
    .unwrap();
    assert_eq!(count, if n < 0 { n } else { n - 1 });
    match stock {
        Err(e) => {
            let mut message = [0; 128];
            let size = k::cli_loc_error(n, &mut message).unwrap();
            assert!(size > 0, "Rust refused {e:?}, K returned {n}");
            assert_eq!(e.as_bytes(), &message[..size as usize]);
        }
        Ok(t) => {
            assert!(n > 0, "K refused {n}");
            let ix = &ix[..n as usize];
            let mut dig = [0; 32];
            assert_eq!(
                k::cli_development_table_plan_digest(bytes, &mut dig).unwrap(),
                32
            );
            assert_eq!(t.plan_digest(), dig);
            let mut label = [0; 73];
            let used = k::cli_development_table_contract_revision(bytes, ix, &mut label).unwrap();
            assert_eq!(
                t.contract_revision().map(str::as_bytes).unwrap_or_default(),
                &label[..used as usize]
            );
            let mut keys = vec![];
            assert_eq!(ix, &published[..n as usize]);
            assert_eq!(digest, t.plan_digest());
            assert_eq!(&revision[..used as usize], &label[..used as usize]);
            for (entry, &slot) in ix[1..].iter().enumerate() {
                let p = slot as usize;
                let tag = bytes[p];
                let id = u64::from_le_bytes(bytes[p + 1..p + 9].try_into().unwrap());
                let r = t.get(tag, id).unwrap();
                assert_eq!(
                    k::cli_development_table_get(bytes, ix, tag, id).unwrap(),
                    slot
                );
                let decoded = &rows[10 * entry..][..10];
                assert_eq!(
                    &decoded[..4],
                    &[tag as u64, id, (p + 13) as u64, r.path.len() as u64]
                );
                for (value, &actual) in r.range.into_iter().chain(r.position).zip(&decoded[4..]) {
                    assert_eq!(value as u64, actual);
                }
                assert_eq!(r.path.as_bytes(), &bytes[p + 13..p + 13 + r.path.len()]);
                let mut offset = p + 13 + r.path.len();
                for x in r.range.into_iter().chain(r.position) {
                    assert_eq!(&bytes[offset..offset + 4], &x.to_le_bytes());
                    offset += 4;
                }
                keys.push((tag, id));
            }
            assert!(keys.windows(2).all(|w| w[0] < w[1]));
            assert_eq!(
                t.node_locations().count(),
                k::cli_development_table_node_locations(bytes, ix).unwrap() as usize
            );
            let mut hits = [0u64; 16];
            let size = k::cli_development_table_nodes_at(
                bytes,
                ix,
                query.as_bytes(),
                line,
                col,
                &mut hits,
            )
            .unwrap();
            let want = t
                .nodes_at(query, line, col)
                .into_iter()
                .map(|(id, _)| id)
                .collect::<Vec<_>>();
            assert_eq!(&hits[..size as usize], want);
        }
    }
    n
}
thread_local! {static INPUT:std::cell::RefCell<Vec<u8>>=const {std::cell::RefCell::new(Vec::new())};}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("scale") {
        return cost_cases::scale();
    }
    let multi = cost_cases::run(1_000_000);
    let seed = 0x69bb7c4195d8ef03u64;
    use std::sync::atomic::{AtomicU32, Ordering};
    static CASE: AtomicU32 = AtomicU32::new(0);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        eprintln!("seed={seed:016x} case={}", CASE.load(Ordering::Relaxed));
        INPUT.with(|b| eprintln!("input (plan, framed files, path, table)={:?}", b.borrow()));
        previous(info);
    }));
    // Keep the map from an ordinary compile. The public cost query
    // charges the supplied Code spans even if they exceed pool length.
    let (mut hello, map) =
        contract::compile_path_mapped(std::path::Path::new("apps/hello/app.contract")).unwrap();
    assert_eq!(hello.bindings.len(), 1);
    // Cross each index leaf boundary, including absent keys between neighbors.
    for count in 8..=15u64 {
        let mut data = b"XST\x01".to_vec();
        data.extend_from_slice(&Sha256::digest(b"leaf"));
        for i in (0..count).rev() {
            row(&mut data, 0, 2 * i, b"leaf", [0, 1, 1, 1, 1, 2]);
        }
        sign(&mut data);
        assert_eq!(read(&data, b"leaf", "leaf", 1, 1), count as i64 + 1);
        let mut ix = [0; 16];
        let n = k::cli_source_map_read_development_table(&data, b"leaf", &mut ix).unwrap();
        for i in 0..count {
            assert_eq!(
                k::cli_loc_rank(&data, &ix[..n as usize], 0, 2 * i + 1).unwrap(),
                u32::MAX
            );
        }
    }
    let mut state = seed;
    let mut done = 0;
    let mut accepted = 0;
    let mut corrupt = 0;
    let mut wrong = 0;
    let mut paths = 0;
    let mut special = 0;
    let mut path = vec![];
    let mut files = vec![];
    let mut wire = vec![];
    let mut plan = [0u8; 160];
    let names = [
        "",
        "app.contract",
        "ß",
        "x",
        "x/y",
        "exact:ui",
        "a\n\"b",
        "世界",
        "~",
        "..",
        "😀",
        "x/../.",
        "\0",
        "é\r\n",
    ];
    for case in 0u32..1_000_000 {
        let bits = next(&mut state);
        CASE.store(case, Ordering::Relaxed);
        let mut span = hello.bindings.iter().next().unwrap().expr;
        span.offset = bits as u32;
        span.len = match case % 5 {
            0 => 0,
            1 => u32::MAX,
            2 => hello.code.len() as u32,
            3 => (bits >> 32) as u32 % 400,
            _ => (bits >> 32) as u32,
        };
        hello.bindings.to_mut()[0].expr = span;
        let mut costs = [0; 4];
        let packed = (u64::from(span.len) << 32) | u64::from(span.offset);
        let n = k::cli_source_map_component_code_costs(
            b"Hello",
            &[0, 5, 0, 0],
            &[0],
            &[1 << 32, 0, u32::MAX as u64],
            &[packed],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            &[],
            hello.code.len() as u64,
            &mut costs,
        )
        .unwrap();
        assert_eq!(n, 1);
        let rust = map.component_code_costs(&hello);
        assert_eq!(rust.len(), 1);
        assert_eq!(
            rust[0].0.as_bytes(),
            &b"Hello"[costs[0] as usize..(costs[0] + costs[1]) as usize]
        );
        assert_eq!(
            (rust[0].1 as u64, rust[0].2 as u64),
            (costs[2], costs[3]),
            "offset={} len={}",
            span.offset,
            span.len
        );
        plan[..8].copy_from_slice(&bits.to_le_bytes());
        plan[8..12].copy_from_slice(&case.to_le_bytes());
        let plan = &plan[..(bits as usize % 161)];
        let mut text = [0u8; 73];
        let mut digest = [0u8; 32];
        let a = names[(bits as usize >> 7) % names.len()];
        let b = names[(bits as usize >> 15) % names.len()];
        let c = names[(bits as usize >> 23) % names.len()];
        let pairs = [(a, b), (b, c), (c, a), (a, c)];
        let pairs = &pairs[..(bits as usize >> 33) % 5];
        files.clear();
        for &(p, s) in pairs {
            frame(&mut files, p.as_bytes());
            frame(&mut files, s.as_bytes());
        }
        path.clear();
        if case % 2 == 0 {
            path.extend_from_slice(b"exact:");
        }
        path.extend_from_slice(a.as_bytes());
        if case & 2 != 0 {
            path.push(b'/');
        }
        path.extend_from_slice(b.as_bytes());
        if case % 7 == 0 {
            path.push((case / 7) as u8)
        }
        if case % 29 == 0 {
            path.extend_from_slice(&bits.to_le_bytes());
        }
        if case % 101 == 0 {
            path.clear();
            path.extend_from_slice(b"valid/name.contract")
        }
        if case % 4096 == 0 {
            path.resize(4097, b'x');
        }
        CASE.store(case, Ordering::Relaxed);
        INPUT.with(|b| {
            let mut b = b.borrow_mut();
            b.clear();
            frame(&mut b, plan);
            frame(&mut b, &files);
            frame(&mut b, &path);
        });
        {
            assert_eq!(k::cli_plan_digest(plan, &mut text).unwrap(), 64);
            assert_eq!(contract::plan_digest(plan).as_bytes(), &text[..64]);
            assert_eq!(k::cli_contract_revision(&files, &mut digest).unwrap(), 32);
            assert_eq!(contract::contract_revision(pairs.iter().copied()), digest);
            assert_eq!(
                k::cli_contract_revision_label(&digest, &mut text).unwrap(),
                73
            );
            assert_eq!(contract::contract_revision_label(&digest).as_bytes(), &text);
            wire.clear();
            wire.extend_from_slice(b"XST\x01");
            wire.extend_from_slice(&Sha256::digest(plan));
            let fields = [0, 24, 1, 1, 3, 2];
            row(&mut wire, 0, bits, &path, fields);
            sign(&mut wire);
            // A valid envelope with just the path changed exposes the private public_path predicate.
            let valid = SourceMap::read_development_table(&wire, plan).is_ok();
            assert_eq!(valid, k::cli_public_path(&path).unwrap());
            if valid {
                paths += 1
            }
            wire.truncate(36);
            let tag = (case / 32) as u8;
            match case % 32 {
                0 => row(&mut wire, tag, bits, b"x", fields),
                1 => row(&mut wire, 0, bits, &path, fields),
                2 => {
                    for _ in 0..2 {
                        row(&mut wire, 0, bits, b"x", fields)
                    }
                }
                3 => {
                    wire.push(9);
                    wire.extend_from_slice(&digest[..bits as usize % 32])
                }
                4 => {
                    row(&mut wire, 1, bits, b"x", fields);
                    wire[45..49].copy_from_slice(&u32::MAX.to_le_bytes())
                }
                5..=11 => {
                    let mut fs = fields;
                    fs[case as usize % 6] = [0, 1, u32::MAX, bits as u32][(case as usize / 32) % 4];
                    row(&mut wire, 0, bits, b"x", fs)
                }
                12 => {
                    row(&mut wire, 0, bits, b"x", fields);
                    wire.truncate(36 + (bits % 38) as usize);
                }
                13 => wire[3] = 0,
                14 => wire[4] ^= 1,
                15 => {
                    wire.push(9);
                    wire.extend_from_slice(&digest);
                    wire.push(0)
                }
                16 => wire.extend_from_slice(plan),
                17 => {}
                _ => {
                    for j in 0..(1 + bits % 6) {
                        let width = if j == 0 {
                            u32::MAX
                        } else {
                            8 + (bits as u32 & 1)
                        };
                        row(
                            &mut wire,
                            if j == 1 { (bits % 9) as u8 } else { 0 },
                            bits.wrapping_sub(j),
                            b"x",
                            [0, width, 1, 1, 3, 2],
                        );
                    }
                    if bits & 2 != 0 {
                        wire.push(9);
                        wire.extend_from_slice(&digest)
                    }
                }
            }
            sign(&mut wire);
            if case % 32 == 18 {
                *wire.last_mut().unwrap() ^= 1;
            }
            if case % 32 == 19 {
                wire.truncate(bits as usize % wire.len());
            }
            INPUT.with(|b| frame(&mut b.borrow_mut(), &wire));
            let status = read(&wire, plan, "x", (case / 32) % 5, (case / 160) % 4);
            if status > 0 {
                accepted += 1
            } else if status == -4 {
                wrong += 1
            } else {
                assert_eq!(status, -2);
                corrupt += 1
            }
            if case % 32 == 0 {
                special += 1
            }
        }
        done += 1;
    }
    println!(
        "{{\"seed\":\"{seed:016x}\",\"per_entry\":{done},\"component_costs\":{done},\"table_ok\":{accepted},\"table_corrupt\":{corrupt},\"digest_mismatch\":{wrong},\"valid_paths\":{paths},\"tag_cases\":{special},\"multi\":{multi}}}"
    );
}
