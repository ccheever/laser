// Reference calls and FFI dispatch are generated from coverage.csv.
use std::hint::black_box;
use std::time::Instant;
mod edges;
type Words = [u64; 3];
include!(env!("CALLS"));

fn nan(single: bool, b: u64) -> bool {
    if single {
        f32::from_bits(b as u32).is_nan()
    } else {
        f64::from_bits(b).is_nan()
    }
}

fn same(single: bool, a: u64, b: u64) -> bool {
    a == b || (nan(single, a) && nan(single, b))
}

fn ordered(single: bool, x: u64) -> u64 {
    let sign = if single { 1 << 31 } else { 1 << 63 };
    if x & sign == 0 {
        sign + x
    } else {
        sign - (x ^ sign)
    }
}

fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn sample(seed: &mut u64, single: bool, i: usize) -> Words {
    let mut a = [next(seed), next(seed), next(seed)];
    for v in &mut a {
        if i % 4 == 1 {
            // Concentrate exponents around 1 for range reduction and cancellation.
            *v = (*v & 0x800fffffffffffff) | ((1016 + ((*v >> 52) & 15)) << 52);
            if single {
                *v = (f64::from_bits(*v) as f32).to_bits() as u64;
            }
        }
        if single {
            *v &= 0xffffffff;
        }
    }
    a
}

fn cases(single: bool, mut visit: impl FnMut(Words)) {
    let mut edge = vec![0, 1, 2, 15];
    for x in [
        0.0_f64,
        -0.0,
        0.1,
        0.25,
        0.5,
        0.9,
        1.,
        1.1,
        1.5,
        1.9,
        2.,
        2.5,
        2.8,
        2.9,
        3.,
        4.,
        5.,
        100.,
        10000.,
        3.0_f64.sqrt(),
        3.0_f64.sqrt() / 3.,
        std::f64::consts::PI,
        -3. / 256.,
        709.,
        -745.,
        88.,
        -104.,
    ] {
        let b = if single {
            (x as f32).to_bits() as u64
        } else {
            x.to_bits()
        };
        edge.extend([b, b.wrapping_sub(1), b + 1]);
    }
    let (p, inf, sign) = if single {
        (23, 0x7f800000, 1u64 << 31)
    } else {
        (52, 0x7ff0000000000000, 1u64 << 63)
    };
    for e in [
        1, 2, 67, 126, 127, 150, 187, 254, 573, 1023, 1075, 1533, 2046,
    ] {
        if e << p < inf {
            edge.extend([(e << p) - 1, e << p, (e << p) + 1]);
        }
    }
    edge.extend([
        inf - 1,
        inf,
        inf + 1,
        inf + 42,
        inf + (1 << (p - 1)),
        inf + (1 << (p - 1)) + 42,
    ]);
    edge.extend([
        0x400921fb000fd5dd,
        0xf7f792b28f600000,
        0x4009b78223aa307c,
        0x401a202bfc89ddff,
    ]);
    let mut seed = 9123;
    for (i, &x) in edge.iter().enumerate() {
        for s in [0, sign] {
            visit([
                (x & (sign - 1)) | s,
                edge[(i * 13 + 5) % edge.len()] & (sign - 1),
                next(&mut seed),
            ]);
        }
    }
    for i in 0..64 {
        visit(sample(&mut seed, single, i));
    }
    if single {
        visit([1266679807, 1300234242, 1115553792]);
    } else {
        for v in [-0.0000000000000002220446049250313_f64, -0.992] {
            visit([v.to_bits(); 3]);
        }
        visit([
            (-(1.0 - f64::EPSILON)).to_bits(),
            f64::MIN.to_bits(),
            f64::MIN.to_bits(),
        ]);
        visit([
            1.1102230246251565e-16_f64.to_bits(),
            (-9.812526705433188e-305_f64).to_bits(),
            1.0894e-320_f64.to_bits(),
        ]);
        visit([16, 16, 0x10000000000000]);
        visit([16, 16, 0x8010000000000000]);
    }
    for x in [1, sign | 1] {
        for y in [1, sign | 1] {
            visit([x, y, 0]);
        }
    }
    for x in [0, sign, inf, sign | inf, inf + 1, inf + (1 << (p - 1)) + 7] {
        for y in [0, sign, inf, sign | inf, inf + 2, inf + (1 << (p - 1)) + 8] {
            for z in [0, inf, sign | inf, inf + 3, inf + (1 << (p - 1)) + 9] {
                visit([x, y, z]);
            }
        }
    }
    visit([0, 0, 0]);
    visit([inf, inf + 1, inf]);
    visit([inf + 1, inf + 42, 0]);
    visit([inf + (1 << (p - 1)) + 42, inf + 1, 0]);
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let id = NAMES.iter().position(|&name| name == args[2]).unwrap();
    let single = id % 2 == 1;
    let n: usize = args.get(3).map(|x| x.parse().unwrap()).unwrap_or(0);
    let mut seed = 0x12480016;
    let replay = |mut visit: &mut dyn FnMut(Words)| {
        cases(single, &mut visit);
        edges::boundaries(id, visit);
        edges::cutoffs(id, visit);
        if let Ok(path) = std::env::var("HARVEST") {
            for line in std::fs::read_to_string(path).unwrap().lines() {
                let mut fields = line.split_whitespace();
                if fields.next() != Some(NAMES[id]) {
                    continue;
                }
                let mut a = [0; 3];
                for (v, s) in a.iter_mut().zip(fields) {
                    *v = s.parse().unwrap();
                }
                visit(a);
                if NAMES[id].starts_with("sincos") {
                    a[1] = 1;
                    visit(a);
                }
            }
        }
    };
    match args[1].as_str() {
        "sqrt-all" => {
            assert_eq!(NAMES[id], "sqrtf");
            for bits in 0..=u32::MAX {
                let want = libm::sqrtf(f32::from_bits(bits)).to_bits();
                let got = kernel(id, [bits as u64, 0, 0]) as u32;
                assert!(same(true, want as u64, got as u64), "sqrtf({bits:08x})");
            }
            println!("sqrtf 4294967296");
        }
        "edges" => replay(&mut |a| {
            let want = reference(id, a);
            let got = kernel(id, a);
            assert!(
                same(single, want, got),
                "{} {a:x?} {want:x} != {got:x}",
                NAMES[id]
            );
        }),
        "shard" => {
            let start: usize = args[4].parse().unwrap();
            seed = 0x12480016u64.wrapping_add(0x9e3779b97f4a7c15u64.wrapping_mul(3 * start as u64));
            for i in start..start + n {
                let a = sample(&mut seed, single, i);
                println!("{} {} {} {}", a[0], a[1], a[2], reference(id, a));
            }
        }
        "vectors" => replay(&mut |a| {
            println!("{} {} {} {}", a[0], a[1], a[2], reference(id, a));
        }),
        "platform" | "volume" => {
            use std::io::Write;
            let stream = args[1] == "volume";
            let mut buf = std::io::BufWriter::with_capacity(1 << 20, std::io::stdout().lock());
            let mut differences = 0u64;
            let mut numerical = 0u64;
            let mut first = None;
            let mut class = 0u64;
            let mut max_ulp = 0u64;
            for i in 0..n {
                let a = sample(&mut seed, single, i);
                let want = reference(id, a);
                if stream {
                    for got in [kernel(id, a), forced(id, a)] {
                        assert!(
                            same(single, want, got),
                            "{} {a:x?} {want:x} != {got:x}",
                            NAMES[id]
                        );
                    }
                    for v in [a[0], a[1], a[2], want] {
                        buf.write_all(&v.to_le_bytes()).unwrap();
                    }
                }
                let got = platform_math(id, a);
                if got != want {
                    differences += 1;
                    if !same(single, got, want) {
                        numerical += 1;
                        if nan(single, got) || nan(single, want) {
                            class += 1;
                        } else {
                            let distance = ordered(single, got).abs_diff(ordered(single, want));
                            max_ulp = max_ulp.max(distance);
                        }
                    }
                    if first.is_none() {
                        first = Some((a, want, got));
                    }
                }
            }
            buf.flush().unwrap();
            drop(buf);
            let report = format!(
                "{} {n} {differences} {numerical} {class} {max_ulp} {first:x?}",
                NAMES[id]
            );
            if stream {
                eprintln!("{report}");
            } else {
                println!("{report}");
            }
        }
        "bench" => {
            let input: Vec<_> = (0..n).map(|i| sample(&mut seed, single, i)).collect();
            for i in 0..9 {
                let mut times = [0; 3];
                let mut sums = [0; 3];
                for j in 0..3 {
                    let arm = (j + i) % 3;
                    let f = black_box(if arm == 1 { kernel } else { reference });
                    let t = Instant::now();
                    sums[arm] = input.iter().fold(0u64, |acc, &a| {
                        acc.wrapping_add({
                            let w = f(id, a);
                            if nan(single, w) {
                                u64::MAX
                            } else {
                                w
                            }
                        })
                    });
                    times[arm] = t.elapsed().as_nanos();
                }
                assert_eq!(sums, [sums[0]; 3]);
                println!("hypot {n} Rust/K/Rust ns {times:?} checksum {}", sums[0]);
            }
        }
        _ => {
            let mut different = 0;
            for i in 0..n {
                let a = sample(&mut seed, single, i);
                let want = reference(id, a);
                let got = kernel(id, a);
                if !same(single, want, got) {
                    if different < 3 {
                        eprintln!("{} {a:x?} {want:x} != {got:x}", NAMES[id]);
                    }
                    different += 1;
                }
            }
            println!("{} {n} {different}", NAMES[id]);
            assert_eq!(different, 0);
        }
    }
}
