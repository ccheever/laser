// Exercise the same name sets through the three namespaces. The Rust
// side uses the pin's is_key, fnv1a, HashMap and stable tuple ordering.
use crate::{k, parse, random, Seed, Seeds};
use exact_game_core::data::fnv1a;
use std::collections::{HashMap, HashSet};

pub fn run(save: bool) {
    let mut seed = 0xf001u64;
    let corpus = [
        "",
        "x",
        "a",
        "abc",
        "α",
        "a.b",
        "32",
        "z",
        "_",
        "0z",
        ".",
        "x/",
        "x/y",
        "k123e9a837ed6c9ad",
        "k20f3c45db681bbef",
        "a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p",
        "a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p.q",
        "foo::X",
        "ab",
        "a\0",
        "9",
        "1.2",
    ];
    let mut count = 0;
    for round in 0..if save { 144 } else { 1_000_000 } {
        let flags = round % 8;
        let mode = round % 3;
        let size = if save { 10 } else { random(&mut seed) % 13 };
        let mut names: Vec<_> = (0..size)
            .map(|_| corpus[random(&mut seed) % corpus.len()])
            .collect();
        if round < 24 {
            names = vec![
                corpus[13], corpus[14], corpus[14], corpus[13], "x", "x", ".", ".", corpus[15],
                corpus[16],
            ];
        }
        let query = if names.is_empty() || round % 2 == 0 {
            corpus[random(&mut seed) % corpus.len()]
        } else {
            names[random(&mut seed) % names.len()]
        };
        let mut bytes = Vec::new();
        let mut rows = Vec::new();
        let words = [0, 0, 1, 2, u64::MAX, 1 << 32];
        for &s in &names {
            let at = bytes.len() as u32;
            bytes.extend_from_slice(s.as_bytes());
            rows.push(k::StKey {
                at,
                past: bytes.len() as u32,
                major: words[random(&mut seed) % 6],
                minor: words[random(&mut seed) % 6],
            });
        }
        let n = rows.len();
        let mut perm: Vec<u32> = (0..n as u32).collect();
        perm.sort_by_key(|&i| {
            let j = i as usize;
            (names[j], rows[j].major, rows[j].minor)
        });
        let lo = perm.partition_point(|&i| names[i as usize] < query) as u32;
        let hi = perm.partition_point(|&i| names[i as usize] <= query) as u32;
        let mut order = vec![u32::MAX; n];
        assert!(k::st_order(&bytes, &rows, &mut order).unwrap());
        assert_eq!(order, perm, "{round} {names:?}");
        let mut pair = [0; 2];
        assert!(k::st_range(&bytes, &rows, &order, query.as_bytes(), &mut pair).unwrap());
        assert_eq!(pair, [lo, hi], "{round} {names:?} {query}");
        let seeds = Seeds((flags & 4 != 0).then_some(Seed::SegmentsUnbounded));
        let mut keys = HashSet::new();
        let mut ids = HashMap::<u64, usize>::new();
        let mut answer = vec![];
        let mut probes = 0i64;
        for (i, &s) in names.iter().enumerate() {
            let id = fnv1a(s.as_bytes());
            let other = ids.get(&id).copied();
            let code = match mode {
                0 => {
                    probes += 2;
                    if keys.contains(s) {
                        1 << 32
                    } else if let Some(first) = other.filter(|_| flags & 2 == 0) {
                        (3 << 32) | first as u64
                    } else {
                        keys.insert(s);
                        ids.insert(id, i);
                        0
                    }
                }
                1 => {
                    let taken = if flags & 1 != 0 {
                        probes += i as i64;
                        names[..i].contains(&s)
                    } else {
                        probes += 1;
                        keys.contains(s)
                    };
                    if taken {
                        1 << 32
                    } else if !parse::is_key(s, seeds) {
                        2 << 32
                    } else {
                        probes += 2;
                        keys.insert(s);
                        if let Some(first) = other.filter(|_| flags & 2 == 0) {
                            (3 << 32) | first as u64
                        } else {
                            ids.insert(id, i);
                            0
                        }
                    }
                }
                _ => {
                    probes += 1;
                    match other {
                        Some(first) if names[first] != s => (3 << 32) | first as u64,
                        Some(_) => 0,
                        None => {
                            ids.insert(id, i);
                            0
                        }
                    }
                }
            };
            answer.push(code);
        }
        let mut decisions = vec![u64::MAX; n];
        let got = k::st_scene_keys(&bytes, &rows, mode, flags, &mut decisions).unwrap();
        assert_eq!(
            (got, &decisions),
            (probes, &answer),
            "{round} {names:?} flags={flags} mode={mode}"
        );
        let binds = binding(&names, &bytes, &rows);
        let packed = table(&names, &bytes, &rows);
        if save {
            let mut record = vec![
                mode as u8,
                flags as u8,
                n as u8,
                query.len() as u8,
                lo as u8,
                hi as u8,
            ];
            record.extend((bytes.len() as u32).to_le_bytes());
            record.extend(probes.to_le_bytes());
            record.extend(query.as_bytes());
            record.extend(bytes);
            for (i, r) in rows.iter().enumerate() {
                record.extend(r.past.to_le_bytes());
                record.extend(r.major.to_le_bytes());
                record.extend(r.minor.to_le_bytes());
                record.extend(perm[i].to_le_bytes());
                record.extend(answer[i].to_le_bytes());
            }
            record.extend(binds);
            record.extend(packed);
            for b in record {
                print!("{b:02x}")
            }
            println!();
        }
        count += 1;
    }
    if !save {
        println!("{count}")
    }
}

fn binding(names: &[&str], bytes: &[u8], rows: &[k::StKey]) -> Vec<u8> {
    let n = names.len() / 2;
    let mut fields = rows[..n].to_vec();
    let mut expected = vec![u32::MAX; n];
    for (i, f) in fields.iter_mut().enumerate() {
        f.major = i as u64;
        if f.minor != 0 {
            expected[i] -= 1;
        }
    }
    let mut faults = vec![];
    let mut probes = 0;
    for (i, s) in names[n..].iter().enumerate() {
        let found = names[..n].iter().position(|v| v == s);
        probes += found.map_or(n, |j| j + 1) as i64;
        faults.push(match found {
            None => 1,
            Some(j) if expected[j] < u32::MAX - 1 => 2,
            Some(j) => {
                expected[j] = i as u32;
                0
            }
        });
    }
    let mut order = vec![0; n];
    let mut slots = vec![0; n];
    let mut errors = vec![0; names.len() - n];
    let got = k::st_bind(
        bytes,
        &fields,
        &rows[n..],
        &mut order,
        &mut slots,
        &mut errors,
    )
    .unwrap();
    assert_eq!(
        (got, &errors, &slots),
        (probes, &faults, &expected),
        "fields {names:?}"
    );
    let mut result = probes.to_le_bytes().to_vec();
    result.extend(faults);
    for x in expected {
        result.extend(x.to_le_bytes());
    }
    result
}

fn table(names: &[&str], pool: &[u8], rows: &[k::StKey]) -> Vec<u8> {
    // Values have the same widths as the key bytes. Their order is
    // independent of the spelling and includes repeated empty ranges.
    let n = rows.len();
    let mut input = rows.to_vec();
    for r in &mut input {
        r.major = u64::from(r.past);
    }
    let mut keyed: Vec<_> = names
        .iter()
        .map(|s| fnv1a(s.as_bytes()))
        .zip(0usize..)
        .collect();
    keyed.sort_unstable();
    let mut inverse = vec![0u32; n];
    let mut at = vec![];
    let mut data = vec![];
    for (i, &(_, j)) in keyed.iter().enumerate() {
        inverse[j] = i as u32;
        at.push(data.len() as u32);
        data.extend_from_slice(names[j].as_bytes());
    }
    let mut ids = vec![0; n];
    let mut rank = vec![0; n];
    let mut keys = vec![0; n];
    let mut starts = vec![0; n];
    let mut order = vec![0; n];
    let mut dst = vec![0; pool.len()];
    assert!(k::st_table(
        pool,
        &input,
        pool,
        &mut ids,
        &mut rank,
        &mut keys,
        &mut starts,
        &mut order,
        &mut dst
    )
    .unwrap());
    assert_eq!(
        (&order, &dst, &starts),
        (&inverse, &data, &at),
        "table {names:?}"
    );
    let mut result = vec![];
    for (i, (id, j)) in keyed.into_iter().enumerate() {
        assert_eq!((keys[i], rank[i]), (id, j as u32), "table {names:?}");
        result.extend(id.to_le_bytes());
        result.extend(at[i].to_le_bytes());
        result.extend(inverse[i].to_le_bytes());
    }
    result.extend(data);
    result
}
