fn wide(v: i128) -> String {
    format!("{} {}", v as u64, v >> 64)
}
fn math(line: &str) {
    let (kind, args) = line.split_once(' ').unwrap();
    let mut args = args.split_whitespace().map(|a| a.parse::<i128>().unwrap());
    let mut take = || args.next().unwrap();
    match kind {
        "share" => {
            let (total, weight, den) = (take() as i64, take(), take());
            println!(
                "share {total} {} {} {}",
                wide(weight),
                wide(den),
                share(total, weight, den)
            );
        }
        "add" => {
            let (a, b) = (take(), take());
            println!("add {} {} {}", wide(a), wide(b), wide(add_fr_weight(a, b)));
        }
        "expand" => {
            let (carry, space, sum, weight, base) =
                (take() as u32, take() as i64, take(), take(), take() as i32);
            let mut r = FrRemainder(f32::from_bits(carry));
            let got = r.expand(space, sum, weight, LayoutUnit::from_raw(base));
            println!(
                "expand {carry} {space} {} {} {base} {} {}",
                wide(sum),
                wide(weight),
                got.raw(),
                if r.0.is_nan() {
                    0x7fc00000
                } else {
                    r.0.to_bits()
                }
            );
        }
        _ => panic!("{line}"),
    }
}
pub fn cases(lines: Vec<String>) {
    for line in lines {
        math(&line);
    }
    let one = ONE_FR;
    for (a, b) in [
        (0, 0),
        (one, -one),
        (1 << 52, 1 << 27),
        ((1 << 53) - 1, -(1 << 53)),
        ((1 << 53) + (1 << 29) + 1, -(1 << 53)),
        (1 << 62, 1 << 62),
        (1 << 86, 1 << 87),
        (1 << 87, -(1 << 86)),
        (1 << 126, -(1 << 125)),
        ((1 << 75) + (1 << 51), 0),
        ((1 << 75) + (3 << 51), 0),
        (i128::MAX, 1),
        (i128::MIN, -1),
        (i128::MAX, i128::MAX),
        ((1 << 75) + (1 << 51) + 1, 0),
        ((1 << 75) + (1 << 51) - 1, 0),
        ((1 << 63) - 1, 1 << 63),
        (-1 << 80, one),
    ] {
        math(&format!("add {a} {b}"));
    }
    for (t, w, d) in [
        (-7, 1, 2i128),
        (7, -1, 2),
        (7, 1, -2),
        (7, 1, 0),
        (7, 0, 1),
        (i32::MAX as i64, i64::MAX as i128, 0),
        (1 << 32, -1 << 72, -7),
        (1 << 32, 1 << 72, -7),
        (1 << 32, 1 << 72, 1 << 64),
        (i32::MAX as i64, 1 << 63, 1 << 64),
        (i32::MAX as i64, 1, i64::MAX as i128),
        (i32::MAX as i64, i64::MAX as i128, 1),
        (1 << 31, -1, 3),
        (1 << 41, 1 << 75, 3 << 75),
        (99, 1 << 63, 3 << 64),
        (99, 1, 1 << 63),
        (5, 1 << 70, 3),
        (i64::MAX, 1 << 63, 1 << 64),
        // The high product is u64::MAX before adding the low limb's carry of two.
        (3, 0x5555_5555_5555_5555_ffff_ffff_ffff_ffff, 1),
    ] {
        math(&format!("share {t} {w} {d}"));
    }
    for (c, s, n, w, b) in [
        (0, 0, 0, 0, 0),
        (0, 1, 0, 0, 0),
        (0, 0, one, one, 0),
        (0, 1, one, one, 1),
        (0, 4, 3 * one, one, 1),
        (0x3f7fffff, 0, one, one, 0),
        (0x3f000000, 1, one, one, 2),
        (0x3f000000, 1, one, one, 1),
        (0, i64::MAX, one, one, 0),
        (0, 1 << 45, 1 << 75, 1 << 63, 0),
        (0, -5, 3 * one, one, -7),
    ] {
        math(&format!("expand {c} {s} {n} {w} {b}"));
    }
    let mut seed = 0x94df2013u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    for _ in 0..48 {
        let w = next() as i128;
        let n = w + next() as i128 + 1;
        let t = next() >> 25;
        math(&format!("add {n} -{w}"));
        math(&format!("expand 0 {t} {n} {w} 0"));
        math(&format!("share {t} {w} {n}"));
    }
}
