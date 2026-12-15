use super::*;
use web::parts::{Cutter, Families, Limits, Out, Part, Source};

type Input = (u8, u8, u8, u8, u32);
fn run(i: usize, mut events: Vec<Input>, starts: Vec<u8>, older: Vec<u8>, limits: Limits) {
    let family = Families::new(starts.iter().map(|n| vec![*n]).collect());
    let parts = older
        .chunks_exact(2)
        .map(|p| Part {
            first: vec![p[0]],
            last: vec![p[1]],
            ..Default::default()
        })
        .collect::<Vec<_>>();
    let lower = [parts.as_slice()];
    let mut cut = Cutter::new(limits, &family, &lower);
    let mut data = Vec::new();
    let mut want = Vec::new();
    events.push((0, 0, 255, 0, 0));
    for (first, last, input, index, length) in events {
        data.extend([first, last, input, index]);
        data.extend(length.to_le_bytes());
        match input {
            255 => cut.finish(),
            254 => cut.row(&[first], length.into()),
            _ => cut.moved(
                input as usize,
                index as usize,
                &Part {
                    first: vec![first],
                    last: vec![last],
                    length,
                    ..Default::default()
                },
            ),
        }
        cut = Cutter::restore(&family, &lower, cut.suspend());
        while let Some(out) = cut.take() {
            let (tag, from, split) = match out {
                Out::Move(i, j) => (1, vec![Source::Part(i, j)], None),
                Out::Write { from, split } => (2, from, split),
            };
            want.extend([tag, from.len() as u8, u8::from(split.is_some())]);
            want.extend((split.unwrap_or(0) as u32).to_le_bytes());
            for source in from {
                want.extend(match source {
                    Source::Rows(n) => [254, n as u8],
                    Source::Part(i, j) => [i as u8, j as u8],
                });
            }
        }
        let kept = cut.kept();
        want.extend([0, kept.len() as u8]);
        want.extend(kept.iter().map(|&n| n as u8));
    }
    codecs::case("cut", i);
    println!(
        "\treturn sw_test_cut(events: {}, want: {}, starts: {}, older: {}, cap: {}, floor: {})",
        literal(&data),
        literal(&want),
        literal(&starts),
        literal(&older),
        limits.cap,
        limits.floor
    );
}

pub fn tests() {
    // The exact marginal length pairs from tests/native_parts/jobs.rs,
    // preserving the gap and family order in single-byte keys.
    for seed in 0..4 {
        let mut events = Vec::new();
        for (pair, lengths) in [[26_996, 27_291], [26_996, 27_291], [261_880, 288]]
            .into_iter()
            .enumerate()
        {
            for (index, n) in lengths.into_iter().enumerate() {
                let k = (pair * 4 + index * 2) as u8;
                let length = n - if seed == pair && index == 1 { 60 } else { 0 };
                events.push((k, k, pair as u8, index as u8, length));
            }
        }
        run(seed, events, vec![8], vec![11, 11], Limits::default());
    }
    let small = Limits {
        cap: 100,
        floor: 30,
    };
    let row = |k, n| (k, k, 254, 0, n);
    let moved = |k, n| (k, k, 0, k, n);
    run(
        4,
        vec![row(2, 50), row(3, 50), row(6, 1), row(8, 78)],
        vec![],
        vec![],
        small,
    );
    run(
        5,
        vec![moved(1, 70), moved(3, 8), moved(5, 50)],
        vec![],
        vec![],
        small,
    );
    run(
        6,
        vec![moved(1, 70), moved(3, 8), moved(5, 50)],
        vec![],
        vec![4, 4],
        small,
    );
    run(
        7,
        vec![moved(1, 40), moved(3, 8), moved(5, 50)],
        vec![],
        vec![2, 2],
        small,
    );
    run(
        8,
        vec![moved(1, 20), moved(3, 8), moved(5, 50)],
        vec![],
        vec![2, 2, 4, 4],
        small,
    );
    run(
        9,
        vec![row(2, 15), row(6, 1), row(8, 12), row(12, 1)],
        vec![4, 10],
        vec![],
        small,
    );
    run(
        10,
        vec![row(3, 2), row(7, 90), row(11, 60)],
        vec![],
        vec![5, 5],
        small,
    );
    let bytes = random(1000);
    for i in 0..25 {
        let v = &bytes[i * 32..];
        let events = (0..23)
            .map(|j| {
                let k = j as u8 * 10;
                let n = u32::from(v[j] % 99) + 1;
                if v[j] % 3 == 0 {
                    (k, k + 2, j as u8 % 3, j as u8, n)
                } else {
                    row(k, n)
                }
            })
            .collect();
        run(
            11 + i,
            events,
            vec![36, 113, 199],
            vec![1, 14, 55, 61, 83, 86, 142, 163, 188, 189],
            small,
        );
    }
}
