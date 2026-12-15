use crate::{decimal, k, random};
fn check(s: &str, hz: u32, unit: u32, flags: u8, save: bool) {
    let mut body = vec![flags, unit as u8];
    body.extend(hz.to_le_bytes());
    body.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    body.extend(s.as_bytes());
    let early = flags & 1 != 0;
    if decimal(s, false) {
        let want = crate::ticks(s, ["t", "s", "ms"][unit as usize], hz, early);
        let mut limbs = [0; 4];
        let code = k::st_ticks(s.as_bytes(), hz, unit, early, &mut limbs).unwrap();
        assert_eq!(code, want.0, "{s:?} hz={hz} unit={unit} {early}");
        if code < 2 {
            let n = limbs
                .into_iter()
                .rev()
                .fold(0u128, |n, d| (n << 32) + d as u128);
            assert_eq!(n, want.1, "{s:?} hz={hz} unit={unit} {early}");
        }
        body.push(want.0 as u8);
        body.extend(want.1.to_le_bytes());
    } else {
        body.push(255)
    }
    let neg = flags & 2 != 0;
    let single = flags & 4 != 0;
    let through = flags & 8 != 0;
    let mut dst = [0];
    let got = k::st_float(
        s.as_bytes(),
        neg,
        single,
        through,
        &mut vec![0; s.len() + 1],
        &mut dst,
    )
    .unwrap();
    let lower = s.to_ascii_lowercase();
    let mut bits = 0u64;
    let status = if ["nan", "inf", "infinity"].contains(&lower.as_str()) {
        2
    } else if lower.starts_with("0x") || lower.starts_with("0b") {
        3
    } else if !decimal(s, true) {
        1
    } else {
        let text = format!("{}{}", if neg { "-" } else { "" }, s.replace('_', ""));
        bits = match (single, through) {
            (true, true) => (text.parse::<f64>().unwrap() as f32).to_bits().into(),
            (true, false) => text.parse::<f32>().unwrap().to_bits().into(),
            _ => text.parse::<f64>().unwrap().to_bits(),
        };
        if (single && f32::from_bits(bits as u32).is_infinite())
            || (!single && f64::from_bits(bits).is_infinite())
        {
            4
        } else {
            0
        }
    };
    assert_eq!(got, status, "{s:?} {flags}");
    if status == 0 {
        assert_eq!(dst[0], bits, "{s:?} {flags}")
    }
    if save {
        body.push(status as u8);
        body.extend(bits.to_le_bytes());
        for b in body {
            print!("{b:02x}")
        }
        println!();
    }
}
pub fn run(save: bool) {
    if save {
        for s in [
            "nan",
            "inF",
            "iNfInITy",
            "0b1",
            "0x2",
            "_",
            "0",
            "1",
            "12",
            "0.0",
            "1_1.22_1",
            "0.0010",
            "1.1",
            "1e999",
            "1E-999",
            "1.000000059604644775390625000000000001",
            "1e-45",
            "3e-324",
            "3.4028236e38",
            "1.7976931348623157e308",
            "340282366920938463463374607431768211455",
            "340282366920938463463374607431768211456",
            "340282366920938463463374607431768211455.1",
            "1000000000000000000000000000000000000000",
            "000000000000000000000000000000000000000001",
        ] {
            for flags in 0..16 {
                for unit in 0..3 {
                    check(
                        s,
                        [1, 60, 1000, u32::MAX][(flags >> 1) as usize % 4],
                        unit,
                        flags,
                        true,
                    );
                }
            }
        }
        return;
    }
    let mut seed = 42209;
    let mut total = 0;
    for i in 0..1_000_000 {
        let mut s = random(&mut seed).to_string();
        if i % 3 != 0 {
            s.push('.');
            for _ in 0..random(&mut seed) % 45 {
                s.push((b'0' + (random(&mut seed) % 10) as u8) as char);
            }
            s.push('0');
        }
        let flags = random(&mut seed) as u8;
        check(&s, (random(&mut seed) as u32).max(1), i % 3, flags, false);
        if i % 4 == 0 {
            s.push_str(&format!("e{}", (random(&mut seed) % 800) as i32 - 400));
            check(&s, 60, 0, flags, false);
        }
        total += 1
    }
    println!("{total}");
}
