include!("check_owned.rs");
use design as k;
type Decisions = std::collections::BTreeMap<String, bool>;
include!("verdict.rs");
fn stream_sweep() {
    let mut seed = 0xb10b37u32;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 8) as usize) % n
    };
    let words = [
        "",
        "x",
        "aa",
        "µ",
        "β",
        "🙂",
        "\n",
        "a\0b",
        "scripts/index.js",
        "\r\n",
    ];
    let mut completed = 0;
    for _ in 0..1_000_000 {
        let count = pick(5);
        let compare = pick(2) != 0;
        let related = pick(5) != 0;
        let mut rows: Vec<Row> = (0..count)
            .map(|_| {
                (
                    words[pick(4)],
                    std::array::from_fn(|_| words[pick(words.len())]),
                    [None, Some(true), Some(false)][pick(3)],
                )
            })
            .collect();
        let mut installed = EditScripts::default();
        for &(name, parts, keys) in &rows {
            installed.route(name, parts, keys)
        }
        let mut candidate = if !compare {
            EditScripts::default()
        } else if related {
            installed.against()
        } else {
            EditScripts::default().against()
        };
        let mut next = rows.clone();
        if count != 0 {
            let j = pick(count);
            match pick(7) {
                0 => next.reverse(),
                1 => next.push(next[j]),
                2 => next[j].0 = words[pick(words.len())],
                3 => next[j].1[pick(5)] = words[pick(words.len())],
                4 => next[j].2 = [None, Some(true), Some(false)][pick(3)],
                5 => {
                    next.remove(j);
                }
                _ => {}
            }
        }
        let mut stream = Verdicts::default();
        for &(name, parts, keys) in &next {
            candidate.route(name, parts, keys);
            if let EditScripts::Compare { seen, .. } = &candidate {
                let cost = parts.iter().map(|s| s.len() as u64).sum();
                stream.push(name, seen[name] as u8, cost);
            }
        }
        let mut text = Vec::new();
        let mut sizes = Vec::new();
        rows.extend(next);
        for &(name, parts, keys) in &rows {
            for s in [name].into_iter().chain(parts) {
                text.extend_from_slice(s.as_bytes());
                sizes.push(s.len() as u32);
            }
            sizes.push(keys.map_or(0, |v| 1 + v as u32));
        }
        let split = sizes[..count * 7].chunks_exact(7)
            .flat_map(|r| r[..6].iter()).sum::<u32>() as usize;
        let mut pos = split;
        let mut reference = installed.against();
        for (fields, &(name, parts, policy)) in sizes[count*7..].chunks_exact(7).zip(&rows[count..]) {
            let end = pos + fields[..6].iter().sum::<u32>() as usize;
            let mut result = [0u64; 2];
            let status = design::web_design_lookup(&text[..split], &sizes[..count*7],
                &text[pos..end], fields, &mut result).unwrap();
            assert_eq!(status, 0);
            reference.route(name, parts, policy);
            let EditScripts::Compare { seen, .. } = &reference else { unreachable!() };
            assert_eq!(result[0], seen[name] as u64);
            assert_eq!(result[1], parts.iter().map(|s| s.len() as u64).sum::<u64>());
            pos = end;
        }
        let mut w = [0; 7];
        let status = design::web_design_scripts(
            &text,
            &sizes,
            count as u32,
            compare as u8,
            related as u8,
            &mut w,
        )
        .unwrap();
        let (a, b, c) = installed.work();
        let (d, e, f) = candidate.work();
        if compare {
            assert_eq!((stream.totals[0], stream.totals[2]), (d as u64, e as u64));
            assert_eq!(
                design::web_design_agrees(related, a as u32, &stream.seen).unwrap(),
                installed.matches(&candidate)
            );
        }
        let expected = [a, b, c, d, e, f, installed.matches(&candidate) as usize].map(|n| n as u64);
        assert_eq!(
            (status, w),
            (0, expected),
            "rows={rows:?} split={count} compare={compare} related={related}"
        );
        live::check(&rows[..count], &rows[count..], compare, related, expected);
        completed += 1;
    }
    println!("{completed}");
}
