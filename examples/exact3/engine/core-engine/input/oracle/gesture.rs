mod large;
mod domains;
extern crate exact_core_engine;
use exact_plan::Value;
use exact_scene::NativeEvent;
use std::{hint::black_box, time::Instant};

mod stock {
    use exact_plan::Value;
    include!("parser.rs");
}
mod k {
    include!("abi/input.rs");
}

type Output = (u32, [u64; 13]);
fn reference(tag: u32, bytes: &[u8]) -> Output {
    let mut dst = [99; 13];
    let parsed = NativeEvent::of(tag).and_then(|kind| {
        stock::parse_core_gesture_commit(kind, std::str::from_utf8(bytes).ok()?)
    });
    let Some((event, args)) = parsed else { return (0, dst) };
    let fields = match args.as_slice() {
        [Value::Record(values)] => values.as_slice(),
        other => other,
    };
    for (i, v) in fields.iter().enumerate() {
        dst[i] = match v {
            Value::Number(x) => x.to_bits(),
            Value::Bool(x) => u64::from(*x),
            _ => { assert_eq!(v.as_str(), Some("mouse")); 1 }
        };
    }
    ((fields.len() as u32) << 8 | event as u32, dst)
}

fn actual(tag: u32, bytes: &[u8]) -> Output {
    let mut dst = [99; 13];
    let code = k::ce_parse_core_gesture_commit(tag, true, bytes.len() as u64, bytes.chunks(256).next().unwrap_or_default(), &mut dst).unwrap();
    (code, dst)
}

fn inputs() -> Vec<(u32, Vec<u8>)> {
    let mut rows = Vec::new();
    for line in include_str!("cases.tsv").lines() {
        let (kind, text) = line.split_once('\t').unwrap();
        rows.push((kind.parse().unwrap(), text.as_bytes().to_vec()));
    }
    rows
}

fn campaign() {
    let rows = inputs();
    let mut seed = 0xabc123u64;
    let mut draw = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize % n
    };
    let tokens = ["", "0", "-0", "1", "3", "0.5", "+.1", "1e+400", "9e-45",
        "-1", "NaN", "inf", "0e", "15", "1e-300", "1e308", "1e-46", "é", " ", "2."];
    let mut valid = 0;
    let mut invalid = 0;
    let mut n = 0;
    for i in 0..1_000_000 {
        let (mut tag, mut bytes) = rows[draw(rows.len())].clone();
        if i % 3 == 0 {
            tag = [11,12,13,16,24,25,26,27,29][draw(9)];
            bytes.clear();
            for j in 0..[2,4,6,7,draw(10)][draw(5)] {
                if j != 0 { bytes.push(b','); }
                bytes.extend_from_slice(tokens[draw(tokens.len())].as_bytes());
            }
        }
        if i % 5 == 0 { tag = draw(256) as u32; }
        if i % 4 == 0 { bytes.insert(draw(bytes.len()+1), draw(256) as u8); }
        if std::str::from_utf8(&bytes).is_err() { invalid += 1; }
        let expected = reference(tag, &bytes);
        assert_eq!(actual(tag, &bytes), expected, "{i} {tag} {bytes:?}");
        valid += usize::from(expected.0 != 0);
        n += 1;
    }
    println!("{n} {valid} {invalid}");
}

fn bench() {
    let inputs = inputs();
    let time = |fun: fn(u32, &[u8]) -> Output| {
        let start = Instant::now();
        let mut sum = 0u64;
        for _ in 0..1000 {
            for (tag, b) in &inputs {
                let (code, dst) = black_box(fun)(*tag, black_box(b));
                sum = dst.into_iter().fold(sum ^ code as u64, |a, b| a.rotate_left(1) ^ b);
            }
        }
        (start.elapsed().as_nanos(), sum)
    };
    for i in 0..7 {
        let (r, k) = if i%2 == 0 { (time(reference),time(actual)) } else {
            let k = time(actual);
            (time(reference),k)
        };
        assert_eq!(r.1,k.1);
        println!("{} {} {} {}",inputs.len()*1000,r.0,k.0,r.1);
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("large") => large::compare(),
        Some("bench") => bench(),
        Some("domains") => domains::vectors(),
        Some("mixed") => domains::campaign(),
        Some("campaign") => campaign(),
        _ => for (tag, bytes) in inputs() {
            let (code, dst) = reference(tag, &bytes);
            assert_eq!(actual(tag, &bytes), (code, dst), "{tag} {bytes:?}");
            println!("{tag}\t{}\t{code}\t{dst:?}", String::from_utf8(bytes).unwrap());
        }
    }
}
