// The batch case starts with a packed loan. The public driver starts
// with separate strings. Both install, compare, measure and retire.
use std::{hint::black_box, time::Instant};

type Answer = ((usize, usize, usize), (usize, usize, usize), bool);

macro_rules! exercise {
    () => {
        pub fn stream(keys: &[String], part: &str) -> super::Answer {
            let mut old = EditScripts::default();
            for key in keys {
                old.route(key, [part; 5], Some(false));
            }
            let mut next = old.against();
            for key in keys {
                next.route(key, [part; 5], Some(false));
            }
            (old.work(), next.work(), old.matches(&next))
        }
    };
}
mod stock {
    use std::{collections::BTreeMap, sync::Arc};
    include!("stock_routes.rs");
    exercise!();

    pub fn batch(text: &[u8], spans: &[u32], split: u32) -> super::Answer {
        let mut old = EditScripts::default();
        let mut next = EditScripts::default();
        let mut pos = 0;
        for (i, s) in spans.chunks_exact(7).enumerate() {
            if i == split as usize {
                next = old.against();
            }
            let mut read = |n: u32| {
                let start = pos;
                pos += n as usize;
                std::str::from_utf8(&text[start..pos]).unwrap()
            };
            let file = read(s[0]);
            let parts = std::array::from_fn(|i| read(s[i + 1]));
            let keys = match s[6] {
                0 => None,
                1 => Some(false),
                2 => Some(true),
                _ => unreachable!(),
            };
            let owner = if i < split as usize { &mut old } else { &mut next };
            owner.route(file, parts, keys);
        }
        assert_eq!(pos, text.len());
        (old.work(), next.work(), old.matches(&next))
    }
}
mod owned {
    use std::sync::Arc;
    include!("storage.rs");
    exercise!();
}
mod linked {
    use design as k;
    use std::sync::Arc;
    include!("verdict.rs");
    include!("linked_routes.rs");
    exercise!();
}

fn batch(text: &[u8], spans: &[u32], split: u32) -> Answer {
    let mut w = [0; 7];
    assert_eq!(design::web_design_scripts(text, spans, split, 1, 1, &mut w).unwrap(), 0);
    let [a, b, c, d, e, f, g] = w.map(|x| x as usize);
    ((a, b, c), (d, e, f), g == 1)
}

fn main() {
    let keys: Vec<_> = (0..16).map(|i| format!("routes/{i}.js")).collect();
    let part = "const item = 'a';\n".repeat(4);
    let mut text = Vec::new();
    let mut spans = Vec::new();
    for key in keys.iter().chain(&keys) {
        for field in std::iter::once(key).chain([&part; 5]) {
            text.extend_from_slice(field.as_bytes());
            spans.push(field.len() as u32);
        }
        spans.push(1);
    }
    let run = |i| match i {
        0 => stock::batch(black_box(&text), &spans, 16),
        1 => batch(black_box(&text), &spans, 16),
        2 | 4 => stock::stream(black_box(&keys), &part),
        5 => owned::stream(black_box(&keys), &part),
        3 => linked::stream(black_box(&keys), &part),
        _ => unreachable!(),
    };
    if let Some(arg) = std::env::args().nth(1) {
        let i = arg.parse::<usize>().unwrap();
        for _ in 0..200 {
            black_box(run(i));
        }
        return;
    }
    for k in 0..6 {
        assert_eq!(run(k), run(2));
    }
    for i in 0..13 {
        let mut times = [0; 6];
        for j in 0..6 {
            let k = if i % 2 == 0 { j } else { 5 - j };
            let start = Instant::now();
            for _ in 0..200 {
                black_box(run(k));
            }
            times[k] = start.elapsed().as_nanos();
        }
        println!("{times:?}");
    }
}
