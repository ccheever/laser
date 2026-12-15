use crate::{decimal, digits, k, random};

fn check(s: &str, radix: u32, exponent: bool, record: bool) {
    let mut limbs = [0; 4];
    let status = k::st_digits(s.as_bytes(), radix, &mut limbs).unwrap();
    let got = match status {
        0 => Err(false),
        1 => Ok(limbs
            .iter()
            .rev()
            .fold(0u128, |n, &d| n << 32 | u128::from(d))),
        2 => Err(true),
        _ => unreachable!(),
    };
    let want = digits(s, radix);
    assert_eq!(got, want, "{s:?} in {radix}");
    let dec = decimal(s, exponent);
    assert_eq!(
        k::st_decimal(s.as_bytes(), exponent).unwrap(),
        dec,
        "{s:?} with exponent {exponent}"
    );
    if record {
        let mut bytes = vec![
            radix as u8,
            exponent as u8,
            dec as u8,
            match want {
                Ok(_) => 1,
                Err(false) => 0,
                Err(true) => 2,
            },
        ];
        bytes.extend(want.unwrap_or(0).to_le_bytes());
        bytes.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        bytes.extend(s.bytes());
        for b in bytes {
            print!("{b:02x}")
        }
        println!();
    }
}
pub fn run(record: bool) {
    if record {
        let mut texts = vec![
            "",
            "1",
            "1.0",
            "01",
            "__",
            "_0",
            "0_",
            "1__0",
            "1_2.3_4E+99",
            "0_.0",
            "1e-0",
            "1E",
            "1E+",
            "1e2.3",
            "1e2e3",
            ".5",
            "2.",
            "123.4.5",
            "0__",
            "90e_0",
            "É",
            "ffffffffffffffffffffffffffffffff",
            "100000000000000000000000000000000",
            "340282366920938463463374607431768211455",
            "340282366920938463463374607431768211456",
            "340282366920938463463374607431768211456z",
        ];
        texts.extend(
            include_str!(env!("ST_VALUES"))
                .split(|c: char| !(c.is_ascii_alphanumeric() || "._+-".contains(c)))
                .filter(|s| s.bytes().any(|c| c.is_ascii_digit())),
        );
        texts.sort();
        texts.dedup();
        for s in texts {
            for r in [2, 10, 16, 36] {
                check(s, r, true, true);
                check(s, r, false, true)
            }
        }
    } else {
        let mut seed = 80717;
        let mut total = 0;
        for i in 0..1_000_000 {
            let mut s = String::new();
            let alphabet = &b"0123456789abcdefZz_.eE+-!"[..[2, 10, 16, 25][i % 4]];
            for _ in 0..random(&mut seed) % 80 {
                s.push(alphabet[random(&mut seed) % alphabet.len()] as char);
            }
            check(&s, 2 + (random(&mut seed) % 35) as u32, i % 3 == 0, false);
            total += 1;
        }
        println!("{total}");
    }
}
