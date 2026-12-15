mod k {
    include!(env!("BINDINGS"));
}
use std::hint::black_box;

fn packed(b: &[u8]) -> u64 {
    let (w, h) = decode(b).unwrap_or_default();
    (u64::from(w) << 32) | u64::from(h)
}

fn main() {
    let input = include_str!(env!("HEADERS"));
    let corpus: Vec<_> = input
        .lines()
        .map(|line| {
            let s = line.split('\t').next().unwrap();
            (0..s.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
                .collect::<Vec<_>>()
        })
        .collect();
    let mode = std::env::args().nth(1).unwrap();
    if mode == "wide" { return wide_cases(); }
    if mode == "generate" {
        let mut seed = 0x13ba74d58c9_u64;
        let mut next = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 32) as usize
        };
        let mut hits = 0;
        let mut panics = 0;
        let hook = std::panic::take_hook();
        for i in 0..1_000_000 {
            let mut s = match i % 5 {
                0 => corpus[next() % 19].clone(),
                1 => format!(
                    "<?x?><!-- {} --><SvG x='>' Width = {}{} hEiGhT='{}' />",
                    next() % 100,
                    next() % 70000,
                    ["px", "PX", "", "%", "em", ".000001", ".999999", ".01"][next() % 8],
                    next() % 68000
                )
                .into_bytes(),
                2 => minimal_jpeg(next() as u8, next() as u16, next() as u16),
                3 => minimal_png(next() as u32 % 65537, next() as u32 % 65537),
                _ => (0..next() % 65).map(|_| next() as u8).collect(),
            };
            if i % 5 != 1 {
                for _ in 0..next() % 4 {
                    if !s.is_empty() {
                        let j = next() % s.len();
                        s[j] = next() as u8;
                    }
                }
            }
            if next() % 4 == 0 {
                s.truncate(next() % (s.len() + 1));
            }
            std::panic::set_hook(Box::new(|_| {}));
            let original = std::panic::catch_unwind(|| packed(&s));
            let _ = std::panic::take_hook();
            let want = original.unwrap_or_else(|_| {
                panics += 1;
                u64::MAX
            });
            let got = k::web_img_dims_decode(&s).unwrap();
            assert_eq!(want, got, "case {i}: {s:?}");
            hits += usize::from(want != 0);
        }
        std::panic::set_hook(hook);
        println!("{} {} {panics}", hits - panics, 1_000_000 - hits);
        return;
    }
    let start = std::time::Instant::now();
    let mut sum = 0u64;
    let mut n = 0;
    for _ in 0..2000 {
        for b in &corpus {
            let v = if mode == "rust" {
                packed(black_box(b))
            } else {
                k::web_img_dims_decode(black_box(b)).unwrap()
            };
            sum = sum.wrapping_add(black_box(v));
            n += 1;
        }
    }
    println!("{} {sum} {n}", start.elapsed().as_nanos());
}
