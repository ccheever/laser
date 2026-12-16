// Independent model of the two operation sequences. IDs are unrelated
// between columns, unlike densely numbered production dictionaries.
mod k {
    include!(env!("EMIT_BINDINGS"));
}
use std::collections::BTreeMap;
fn main() {
    let mut seed = 7321u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % u32::MAX
    };
    let mut overlays = BTreeMap::new();
    let mut history = Vec::new();
    let mut entries = Vec::new();
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    for i in 0..n {
        entries.clear();
        overlays.clear();
        let mut design = None;
        for _ in 0..next() % 7 {
            let (a, b, text) = (next() % 6, next() % 6, next());
            entries.extend([a, b, text]);
            overlays.insert(a, text);
            overlays.insert(b, text);
            design = Some((b, text));
        }
        let (raw, key) = (next() % 8, next() % 8);
        let contract = overlays
            .get(&key)
            .or_else(|| overlays.get(&raw))
            .copied()
            .unwrap_or(u32::MAX);
        let design = design
            .filter(|(b, _)| *b == key)
            .map_or(u32::MAX, |(_, v)| v);
        for (op, expected) in [(21, contract), (27, design)] {
            assert_eq!(
                k::cli_emit_overlay(op, raw, key, &entries).unwrap(),
                i64::from(expected),
                "{i} {op} {raw} {key} {entries:?}"
            );
        }
        history.clear();
        let modules = next() as usize % 5;
        let all = i % 2 == 0;
        let ops = &[21u64, 22, 23, 24, 24, 24, 24, 30, 25];
        let steps = if all { 2 } else { 5 + modules };
        let failure = next() as usize % (2 * steps);
        let errors = u64::from(2 + next() % 8);
        let text = if contract == u32::MAX {
            next()
        } else {
            contract
        };
        let plan = next();
        for j in 0..=steps {
            let mut req = [u64::MAX; 9];
            let status = k::cli_emit_driver(
                if all { 3 } else { 1 },
                raw,
                key,
                &entries,
                &history,
                &mut req,
            )
            .unwrap();
            assert_eq!(req[6], u64::from(raw), "{i} {history:?}");
            if j > failure {
                assert_eq!(
                    (status, req[5], req[7]),
                    (10, if all { errors } else { 1 }, 1),
                    "{i} {history:?}"
                );
                break;
            }
            if j == steps {
                assert_eq!(
                    (status, req[4], req[7]),
                    (0, plan as u64, 0),
                    "{i} {history:?}"
                );
                break;
            }
            let op = if all && j == 1 {
                31
            } else if j >= steps - 2 && !all {
                ops[9 - steps + j]
            } else {
                ops[j]
            };
            assert_eq!(status, 2, "{i} {history:?}");
            assert_eq!(&req[..4], &[1, 1, j as u64, op], "{i} {history:?}");
            if j == 0 {
                assert_eq!(req[4], contract as u64, "{i}");
            } else {
                assert_eq!(req[8], text as u64, "{i}");
            }
            if op == 24 {
                assert_eq!(req[4], (j - 3) as u64, "{i}");
            }
            if op == 25 {
                assert_eq!(req[5], 1, "{i}");
            }
            let stage = if j == 0 { 10 } else { 11 };
            assert_eq!(req[7], stage, "{i}");
            let value = if j == 0 {
                text
            } else if j + 1 == steps {
                plan
            } else {
                next()
            };
            let size = if j == failure {
                errors
            } else if op == 23 {
                modules as u64
            } else {
                0
            };
            history.extend([
                1,
                1,
                j as u64,
                (j == failure) as u64,
                op,
                value as u64,
                size,
                stage,
                raw as u64,
            ]);
        }
        let mut src = [0u32; 24];
        let mut dst = [0; 24];
        for v in &mut src {
            *v = next();
        }
        let m = i % 5;
        if i % 3 == 0 {
            src[4] = u32::MAX;
        }
        assert_eq!(
            k::cli_emit_batch(&src[..6 * m], &mut dst).unwrap(),
            m as i64,
            "{i} {src:?}"
        );
        assert_eq!(dst[..6 * m], src[..6 * m], "{i}");
        dst.fill(0);
        src[4] = next();
        if i % 3 == 1 && i % 4 != 0 {
            src[2] = u32::MAX;
        }
        let split = 5 * (i % 4);
        let end = split + 4 * (i % 3);
        let len = end + i % 2;
        assert_eq!(
            k::cli_emit_lease(&src[..split], &src[split..end], &src[end..len], &mut dst).unwrap(),
            len as i64,
            "{i} {src:?}"
        );
        assert_eq!(dst[..len], src[..len], "{i}");
    }
    println!("driver cases {n}");
}
