fn integer(s: &str, signed: bool) {
    use std::num::IntErrorKind::*;
    let want = if signed {
        s.parse::<i64>().map(|x| x as u64)
    } else {
        s.parse::<u64>()
    };
    let mut v = [42];
    let code = base_integer(s.as_bytes(), signed, &mut v).unwrap();
    match want {
        Ok(x) => assert_eq!((code, v), (0, [x]), "{s}"),
        Err(e) => assert_eq!(
            (code, v),
            (
                match e.kind() {
                    Empty => 1,
                    InvalidDigit => 2,
                    PosOverflow => 3,
                    NegOverflow => 4,
                    _ => panic!(),
                },
                [42]
            ),
            "{s}"
        ),
    }
}
fn float(s: &str, single: bool) {
    let want = if single {
        s.parse::<f32>().map(|x| x.to_bits() as u64)
    } else {
        s.parse::<f64>().map(f64::to_bits)
    };
    let mut v = [42];
    let code = base_float(s.as_bytes(), single, &mut v).unwrap();
    if let Ok(x) = want {
        if single && f32::from_bits(x as u32).is_nan() {
            assert!(code==0 && f32::from_bits(v[0] as u32).is_nan(), "{s}");
        } else if !single && f64::from_bits(x).is_nan() {
            assert!(code==0 && f64::from_bits(v[0]).is_nan(), "{s}");
        } else {
            assert_eq!((code, v), (0, [x]), "{s}");
        }
    } else {
        assert_eq!((code, v), (if s.is_empty() { 1 } else { 2 }, [42]), "{s}");
    }
}
fn main() {
    let mut g = Seed(29474653);
    let mut buf = [0; 350];
    for s in [
        "",
        "+",
        "-0",
        "+1",
        "-NaN",
        "iNfINity",
        "0.",
        ".5",
        "-e1",
        "1e",
        "1e-",
        "1e+9999999999999",
        " 1",
        "-9223372036854775808",
        "-9223372036854775809",
        "18446744073709551615",
        "18446744073709551616",
        "5e-324",
        "1.7976931348623157e308",
        "1.000000059604644775390625",
        &"7".repeat(1024),
    ] {
        for flag in [false, true] {
            integer(s, flag);
            float(s, flag);
        }
    }
    for i in 0..12000 {
        let x = match i {
            0 => 0,
            1 => 1 << 63,
            2 => 1,
            3 => u64::MAX,
            4 => 0x7fefffffffffffff,
            5 => 0x7f7fffff,
            6..=2053 => (i - 6) << 52,
            _ => g.next(),
        };
        for flag in [false, true] {
            let s = if flag {
                (x as i64).to_string()
            } else {
                x.to_string()
            };
            integer(&s, flag);
            let n = base_digits(x, flag, &mut buf).unwrap();
            assert_eq!(&buf[..n as usize], s.as_bytes());
            assert_eq!(base_digits(x, flag, &mut buf[..s.len() - 1]).unwrap(), -1);
            let s = if flag {
                f32::from_bits(x as u32).to_string()
            } else {
                f64::from_bits(x).to_string()
            };
            let n = base_display(x, flag, false, &mut buf).unwrap();
            assert_eq!(
                std::str::from_utf8(&buf[..n as usize]).unwrap(),
                s,
                "{x:x} single {flag}"
            );
            assert_eq!(
                base_display(x, flag, false, &mut buf[..s.len() - 1]).unwrap(),
                -1
            );
            float(&s, flag);
            float(
                &format!("{}.{}e{}", x, g.next(), (g.next() % 700) as i32 - 350),
                flag,
            );
            if !flag && f64::from_bits(x).is_finite() {
                let s = serde_json::to_string(&f64::from_bits(x)).unwrap();
                let n = base_display(x, false, true, &mut buf).unwrap();
                assert_eq!(std::str::from_utf8(&buf[..n as usize]).unwrap(), s, "{x:x}");
            }
        }
    }
    println!("24000 integer and float traces plus boundaries");
    let mut count=0;
    for i in 0..1_000_000 {
        let a=g.next();
        let b=g.next();
        let exp=(b%760) as i32-380;
        let mut s=match i%8 {
            0=>format!("-{a}"),
            1=>format!("+{a}"),
            2=>format!("{a}.{b}e{exp}"),
            3=>format!(".{a}E+{b}"),
            4=>format!("{a}e-"),
            5=>format!("{}{}{}", "0".repeat(i%65),a,b),
            6=>format!("{}",(1u128<<63)+(a%1000) as u128-500),
            _=>format!("{}",(1u128<<64)+(a%1000) as u128-500),
        };
        if i%13==0 {s.push((b%128) as u8 as char);}
        for flag in [false,true] {integer(&s,flag);float(&s,flag);}
        count+=1;
    }
    println!("{count} generated integers and decimals per signedness and precision");
    let s = "1.2345678901234567e-10";
    bench(
        "float64",
        20000,
        || {
            let mut v = [0];
            assert_eq!(base_float(bb(s.as_bytes()), false, &mut v).unwrap(), 0);
            v[0]
        },
        || bb(s).parse::<f64>().unwrap().to_bits(),
    );
}
