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

pub fn queued() {
    let family = Families::default();
    let mut cut = Cutter::new(
        Limits {
            cap: 100,
            floor: 30,
        },
        &family,
        &[],
    );
    let key = b"first";
    cut.resume(key, &[1, 3]);
    let kept = cut.kept();
    codecs::case("resume", 0);
    println!("\tvar s: FixedArray[u64, 16]=fixed_new()\n\tvar last: FixedArray[u8, 5]=fixed_new()\n\tvar a: FixedArray[u64, 2]=fixed_new()\n\tvar kept: FixedArray[u64, 2]=fixed_new()");
    println!("\ta[0]=1\n\ta[1]=3");
    println!("\tif not sw_cut_resume(edit s: s.as_mut_slice(), edit dst: last.as_mut_slice(), edit saved: kept.as_mut_slice(), last: {}, kept: a.as_slice()): return false",literal(key));
    println!(
        "\tif sa_compare(a: last.as_slice(), b: {})!=0 or s[5]!={}: return false",
        literal(key),
        kept.len()
    );
    println!("\treturn kept[0]=={} and kept[1]=={}", kept[0], kept[1]);

    let mut cut = Cutter::new(
        Limits {
            cap: 100,
            floor: 30,
        },
        &family,
        &[],
    );
    for j in 0..4 {
        cut.moved(
            3,
            j,
            &Part {
                first: vec![j as u8],
                last: vec![j as u8],
                length: 60,
                ..Default::default()
            },
        );
    }
    cut.row(b"y", 50);
    cut.row(b"z", 10);
    cut.finish();
    let mut cut = Cutter::restore(&family, &[], cut.suspend());
    let mut answers = Vec::new();
    while let Some(out) = cut.take() {
        let words = match out {
            Out::Move(i, j) => [1, 1, 0, 0, i as u64, j as u64],
            Out::Write { from, split } => {
                let [Source::Rows(n)] = from[..] else {
                    unreachable!()
                };
                [
                    2,
                    1,
                    u64::from(split.is_some()),
                    split.unwrap_or(0),
                    u32::MAX.into(),
                    n as u64,
                ]
            }
        };
        answers.push(words);
    }
    assert_eq!(answers.len(), 5);
    codecs::case("queue", 0);
    println!("\tvar q: FixedArray[u32, 2]=fixed_new()\n\tvar tape: FixedArray[u64, 18]=fixed_new()\n\tvar src: FixedArray[u64, 2]=fixed_new()\n\tvar s: FixedArray[u64, 16]=fixed_new()\n\ts[8]=1");
    let take = |j: usize| {
        println!("\tlet at{j}=sw_cut_take(edit q: q.as_mut_slice(), tape: tape.as_slice())\n\tif at{j}==SW_NONE: return false");
        for (i, n) in answers[j].iter().enumerate() {
            println!("\tif tape[at{j}+{i}]!={n}: return false");
        }
    };
    for j in 0..5 {
        let (op, a, b) = if j < 4 { (1, 3, j) } else { (2, u32::MAX, 2) };
        println!("\tsrc[0]={a}\n\tsrc[1]={b}");
        if j >= 3 {
            println!("\tif sw_cut_enqueue(edit q: q.as_mut_slice(), edit tape: tape.as_mut_slice(), op: {op}, state: s.as_slice(), src: src.as_slice())!=24: return false");
            take(j - 3);
        }
        println!("\tif sw_cut_enqueue(edit q: q.as_mut_slice(), edit tape: tape.as_mut_slice(), op: {op}, state: s.as_slice(), src: src.as_slice())!=0: return false");
    }
    for j in 2..5 {
        take(j);
    }
    println!("\treturn sw_cut_take(edit q: q.as_mut_slice(), tape: tape.as_slice())==SW_NONE and q[0]==0 and q[1]==0");
}
