// @ref LLP 0040#decimal-input — independent bit and status oracle.
use laser_decimal::read_decimal;

fn check(s: &str) {
    for single in [false, true] {
        let got = read_decimal(s.as_bytes(), single).expect("native execution");
        let expected = if single {
            s.parse::<f32>().map(|x| u64::from(x.to_bits()))
        } else {
            s.parse::<f64>().map(f64::to_bits)
        };
        let pair = match expected {
            Ok(bits) => (0, bits),
            Err(_) if s.is_empty() => (1, 0),
            Err(_) => (2, 0),
        };
        assert_eq!((got.status, got.bits), pair, "{s} single={single}");
    }
}

#[test]
fn decimal_edges() {
    for s in [
        "",
        "+",
        "-",
        "0",
        "-0.0",
        "+.0e-3",
        ".",
        "1.e2",
        "-nan",
        "nAn",
        "inf",
        "+INFINITY",
        "-inf",
        "infi",
        "01e-",
        "++1",
        "00..0",
        "-.e0",
        "1\0",
        "1.",
        " 1",
        "1 ",
        "１",
        "5e-324",
        "2.4703282292062327e-324",
        "2.2250738585072014e-308",
        "1.7976931348623157e308",
        "1.7976931348623159e308",
        "3.4028235677973366e38",
        "1.1754943508222875e-38",
        "7.006492321624085e-46",
        "1e-45",
        "-1e65536",
        "-0.1e-65536000000000000",
        "1e9999999999999a",
        "9007199254740993",
        "9007199254740995",
        "16777217",
        "16777219",
        "8388608.5",
        "8388609.5",
        "4503599627370496.5",
        "4503599627370497.5",
    ] {
        check(s)
    }
    for half in [
        "1.000000059604644775390625",
        "1.00000000000000011102230246251565404236316680908203125",
    ] {
        for zeros in [0, 742, 745, 781, 800, 1024, 65537] {
            let s = format!("{half}{}", "0".repeat(zeros));
            check(&s);
            check(&format!("-{s}1"));
        }
    }
    for byte in 128..=255 {
        let got = read_decimal(&[b'1', byte], false).unwrap();
        assert_eq!(got.status, 2);
    }
}

#[test]
fn scale_sweep() {
    let mut state = 0x8fd8_920c_7546_7021u64;
    for e in -28..=28 {
        for n in [
            1,
            (1 << 24) - 1,
            1 << 24,
            (1 << 24) + 1,
            (1 << 53) - 1,
            1 << 53,
            (1 << 53) + 1,
            9_999_999_999_999_999_999u64,
        ] {
            check(&format!("-000{n}e{e}"));
        }
        for i in 0..4096 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let n = state % 10u64.pow(1 + i % 19);
            check(&format!("{n}e{e}"));
            check(&format!("{}.{:02}e{e}", n / 100, n % 100));
        }
    }
}

#[test]
fn long_inputs() {
    for len in [799, 800, 801, 1000, 4000] {
        for e in [-324, -323, -307, -45, -44, 0, 38, 39, 308, 309] {
            let mut digits: String = "9876543210".chars().cycle().take(len - 1).collect();
            digits.push('1');
            check(&format!("{digits}e{}", e - len as i32));
        }
    }
}

// (2^54 - 1) * 2^-1075 is a 768-digit midpoint. Carry into the next
// exponent on a tie. Perturb it by one unit at significant digit 802.
#[test]
fn long_midpoint() {
    let mut digits: Vec<u8> = ((1u64 << 54) - 1)
        .to_string()
        .bytes()
        .rev()
        .map(|b| b - b'0')
        .collect();
    for _ in 0..1075 {
        let mut carry = 0;
        for digit in &mut digits {
            let n = 5 * *digit + carry;
            *digit = n % 10;
            carry = n / 10;
        }
        if carry != 0 {
            digits.push(carry);
        }
    }
    assert_eq!(digits.len(), 768);
    let text = |v: &[u8]| {
        v.iter()
            .rev()
            .map(|n| char::from(b'0' + n))
            .collect::<String>()
    };
    let center = text(&digits);
    digits[0] -= 1;
    let below = text(&digits) + "9".repeat(34).as_str();
    let above = format!("{center}{}1", "0".repeat(33));
    for (s, mag) in [
        (format!("{below}e-1109"), (1 << 53) - 1),
        (format!("{center}e-1075"), 1 << 53),
        (format!("{above}e-1109"), 1 << 53),
    ] {
        for (sign, mask) in [("", 0), ("-", 1 << 63)] {
            let t = format!("{sign}{s}");
            check(&t);
            assert_eq!(read_decimal(t.as_bytes(), false).unwrap().bits, mag | mask);
        }
    }
}

#[test]
fn constants() {
    let source = include_str!("decimal.lsrk");
    for j in 1..=27 {
        let f = 5u128.pow(j);
        let reciprocal = (1u128 << (64 + f.ilog2())) / f;
        assert!(source.contains(&format!("if j=={j}: return {reciprocal:#x}")));
        assert_eq!(j * 217706 / 65536, 10u128.pow(j).ilog2());
    }
}

#[test]
fn independent_calls() {
    std::thread::scope(|scope| {
        for k in 0..8 {
            scope.spawn(move || {
                let mut input = vec![b'0'; 1024];
                for i in 1..=50 {
                    let s = format!("{}{}e-800", k + 1, "3".repeat(800 + i));
                    input[..s.len()].copy_from_slice(s.as_bytes());
                    let parsed = read_decimal(&input[..s.len()], false).unwrap();
                    input.fill(b'9');
                    assert_eq!(parsed.status, 0);
                    assert_eq!(parsed.bits, s.parse::<f64>().unwrap().to_bits());
                }
            });
        }
    });
}

#[test]
fn cancellation_and_storage_limit() {
    // Exponent accumulation deliberately stops just as the pinned Rust
    // standard library does. Exact real arithmetic would give one here.
    for n in [65_535, 65_536, 70_000, 655_360, 700_000, 1_000_000] {
        check(&format!("0.{}1e{}", "0".repeat(n), n + 1));
        check(&format!("1{}e-{n}", "0".repeat(n)));
    }
    for len in [799, 800, 801] {
        for k in [-323, -322, -307, 308, 309] {
            check(&format!("{}e{}", "9".repeat(len), k - len as i32));
        }
    }
}

#[test]
fn reciprocal_boundaries() {
    // Regenerate the exact normalized product using a wide Rust type.
    // Demand cases on either side of the two ambiguous high words.
    let mut seed = 0xd7a1_442b_881c_547cu64;
    for j in 1..=27 {
        let f = 5u128.pow(j);
        let inverse = (1u128 << (64 + f.ilog2())) / f;
        let mut seen = 0u8;
        for i in 0..1_000_000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            // The exact binary64 tie with an odd coefficient times
            // 5^j is easy to miss in a random 19-digit sample.
            let tie = 5u128.pow(j) * ((1 << 53) + 1);
            let n = if i == 0 && tie < 10u128.pow(19) {
                tie as u64
            } else {
                1_000_000_000_000_000_000 + seed % 8_999_999_999_999_999_999
            };
            if n % 10 == 0 {
                continue;
            }
            let a = n << n.leading_zeros();
            let head = ((a as u128 * inverse) >> 64) as u64;
            let half = 1u64 << (head.ilog2() - 53);
            let rest = head % (2 * half);
            if (half - 2..=half + 1).contains(&rest) {
                check(&format!("{n}e-{j}"));
                seen |= 1 << (rest + 2 - half);
                if seen == 15 {
                    break;
                }
            }
        }
        assert_eq!(seen, 15, "negative scale {j}");
    }
}
