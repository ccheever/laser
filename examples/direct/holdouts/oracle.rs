//! @ref LLP 0046.044.000#holdouts — small exhaustive domains for three
//! externally chosen specifications. Run in the disposable replay directory.
use std::io::{BufWriter, Write};

fn show<T: std::fmt::Debug>(items: &[T]) -> String {
    format!("{items:?}").replace(' ', "")
}

fn output(name: &str) -> impl Write {
    BufWriter::new(std::fs::File::create(format!("{name}.cases")).unwrap())
}

fn arrays(n: u32, k: u32) -> impl Iterator<Item = Vec<u32>> {
    (0..(n + 2).pow(k)).map(move |mut code| {
        (0..k)
            .map(|_| {
                let value = code % (n + 2);
                code /= n + 2;
                if value == n + 1 { u32::MAX } else { value }
            })
            .collect()
    })
}

// Follow one path. Compare its k-th and 2k-th entries only after
// recording all 2k hops, so exhaustion never inspects another link.
fn cycle(links: &[u32], start: u32, limit: u64) -> u64 {
    if limit == u64::MAX || start as usize >= links.len() {
        return u64::MAX;
    }
    let mut path = vec![start];
    for k in 1..=limit {
        let k = k as usize;
        while path.len() <= 2 * k {
            let Some(&next) = links.get(*path.last().unwrap() as usize) else {
                return u64::MAX;
            };
            path.push(next);
        }
        if path[k] == path[2 * k] {
            return k as u64;
        }
    }
    0
}

// Explicit visited set instead of the K step-count shortcut.
fn chain(links: &[u32], mut start: u32, limit: u32) -> u64 {
    if links
        .iter()
        .chain([&start])
        .any(|&t| t != u32::MAX && t as usize >= links.len())
    {
        return u64::MAX;
    }
    let mut seen = std::collections::BTreeSet::new();
    while start != u32::MAX {
        if !seen.insert(start) || seen.len() > limit as usize {
            return limit as u64 + 1;
        }
        start = links[start as usize];
    }
    seen.len() as u64
}

fn main() {
    varints();
    overlaps();
    buckets();
    // @ref LLP 0046.044.001#exact-indexed-access — larger rings,
    // delayed entries, bad final links and limits with equal low words.
    let mut rings = output("rings");
    for n in [4u32, 7, 32, 129] {
        let len = u64::from(n);
        for last in [0, n / 2, n - 1, n] {
            let links = (1..n).chain([last]).collect::<Vec<_>>();
            for limit in [
                0,
                1,
                len - 1,
                len,
                len + 1,
                1 << 32,
                (1 << 32) + 1,
                u64::MAX - 1,
                u64::MAX,
            ] {
                writeln!(
                    rings,
                    "{} 0 {limit} => {}",
                    show(&links),
                    cycle(&links, 0, limit)
                )
                .unwrap();
            }
        }
    }
    let mut c = output("cycle");
    let mut l = output("chain");
    let mut s = output("swaps");
    for n in 0..=3 {
        for v in arrays(n, n) {
            for start in (0..=n).chain([u32::MAX]) {
                for k in [0, 1, 2, 3, 4, u64::MAX - 1, u64::MAX] {
                    writeln!(c, "{} {start} {k} => {}", show(&v), cycle(&v, start, k)).unwrap();
                }
                for k in [0, 1, 2, 3, 4, u32::MAX] {
                    writeln!(l, "{} {start} {k} => {}", show(&v), chain(&v, start, k)).unwrap();
                }
            }
        }
        let original = &[0u64, u64::MAX, 1u64 << 63][..n as usize];
        for p in (0..=5).flat_map(|k| arrays(n, k)) {
            let mut a = original.to_vec();
            let ok = p.len() % 2 == 0 && p.iter().all(|&x| x < n);
            if ok {
                for pair in p.chunks_exact(2) {
                    a.swap(pair[0] as usize, pair[1] as usize);
                }
            }
            writeln!(
                s,
                "{} {} => {} {}",
                show(original),
                show(&p),
                ok as u32,
                show(&a)
            )
            .unwrap();
        }
    }
}

// @ref LLP 0047.001#compose-a-validated-interval-with-a-field-loan
// Use slices of the remaining records rather than the cursor arithmetic
// in the machine listing. Include the delimiter for empty intervals.
fn reduce(parts: &[u32], items: &[u32], values: &[u64]) -> Option<u64> {
    if parts.len() % 2 != 0 || items.len() % 2 != 0 {
        return None;
    }
    let mut rest = items;
    let mut result = 0u64;
    for pair in parts.chunks_exact(2) {
        if pair[0] as usize != items.len() - rest.len() {
            return None;
        }
        let count = pair[1].checked_sub(pair[0])? as usize;
        if count % 2 != 0 {
            return None;
        }
        let (group, suffix) = rest.split_at_checked(count)?;
        for record in group.chunks_exact(2) {
            let v = values.get(record[0] as usize)?;
            result = (result << 1) ^ v ^ u64::from(record[1]);
        }
        result = (result << 1) ^ 1;
        rest = suffix;
    }
    rest.is_empty().then_some(result)
}

fn buckets() {
    let mut out = output("buckets");
    let mut emit = |p: &[u32], i: &[u32], v: &[u64]| {
        writeln!(
            out,
            "{} {} {} => {}",
            show(p),
            show(i),
            show(v),
            reduce(p, i, v).unwrap_or(u64::MAX)
        )
        .unwrap()
    };
    let values = [7, 11, (1 << 63) + 19];
    for len in 0..=4 {
        for cuts in arrays(4, len) {
            for n in 0..=4 {
                emit(&cuts, &[2, 7, 0, 5][..n], &values)
            }
        }
    }
    for n in 0..=3 {
        for v in arrays(n, 3) {
            for a in (0..=6).step_by(2) {
                for b in (a..=6).step_by(2) {
                    emit(
                        &[0, a, a, b, b, 6],
                        &[v[0], 3, v[1], 11, v[2], 17],
                        &values[..n as usize],
                    );
                }
            }
        }
    }
}

// @ref LLP 0046.044#a-bounded-hardware-trial — the oracle counts
// active extents at each sorted event independently of the K recurrence.
fn overlap2(spans: &[u32]) -> u64 {
    let mut events = std::collections::BTreeMap::<u32, i32>::new();
    if spans.len() % 2 != 0 || !spans.iter().step_by(2).is_sorted() {
        return u64::MAX;
    }
    for pair in spans.chunks_exact(2) {
        if pair[0] >= pair[1] {
            return u64::MAX;
        }
        *events.entry(pair[0]).or_default() += 1;
        *events.entry(pair[1]).or_default() -= 1;
    }
    let (mut prev, mut active, mut result) = (0, 0, 0);
    for (end, n) in events {
        if active >= 2 {
            result += u64::from(end - prev);
        }
        prev = end;
        active += n;
    }
    result
}

fn overlaps() {
    let mut file = output("overlap2");
    for v in (0..=6).flat_map(|n| arrays(3, n)).chain([
        vec![0, u32::MAX, 0, u32::MAX, 0, u32::MAX],
        vec![0, 6, 0, 3, 2, 6, 6, 10, 6, 10, 7, 11, 12, 42, 17, 40],
        vec![0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7],
    ]) {
        writeln!(file, "{} => {}", show(&v), overlap2(&v)).unwrap();
    }
}

// Split at terminators and decode each complete group backwards in
// u128. This oracle accepts padded encodings and preserves failed edits.
fn leb128(bytes: &[u8], dst: &mut [u64]) -> u64 {
    let mut count = 0;
    for group in bytes.split_inclusive(|b| *b < 128) {
        if count == dst.len() || group.len() > 10 || group.last().unwrap() >= &128 {
            return u64::MAX;
        }
        let value = group
            .iter()
            .rev()
            .fold(0u128, |n, b| 128 * n + u128::from(b & 127));
        let Ok(word) = u64::try_from(value) else {
            return u64::MAX;
        };
        dst[count] = word;
        count += 1;
    }
    count as u64
}

fn varints() {
    let mut file = output("leb128");
    let mut run = |src: &[u8]| {
        for size in [0, 1, 2, 5] {
            let mut dst = vec![0xfeed_f00d_dead_beef; size];
            let before = show(&dst);
            let status = leb128(src, &mut dst);
            writeln!(file, "{} {before} => {status} {}", show(src), show(&dst)).unwrap();
        }
    };
    for n in 0..=4 {
        for code in arrays(4, n) {
            let bytes = code
                .iter()
                .map(|v| match v {
                    0 => 0,
                    1 => 1,
                    2 => 127,
                    3 => 128,
                    4 => 129,
                    _ => 255,
                })
                .collect::<Vec<_>>();
            run(&bytes);
        }
    }
    for n in 8..=11 {
        for end in 0..=255 {
            let mut src = vec![42];
            src.extend(vec![255; n]);
            src.extend([end, 0]);
            run(&src);
        }
    }
}
