// Native comparisons use the same release library as the linked facade.
// A fixed stream and the failing input are enough to reproduce a mismatch.
use super::{k, random};
use exact_core_eval as ce;
use exact_plan::{bytes::Reader, Plan, SlotsId, Value};

const COUNT: usize = 1_000_000;

fn equal_bits(a: u64, b: u64) -> bool {
    a == b || (f64::from_bits(a).is_nan() && f64::from_bits(b).is_nan())
}

fn angles() {
    let mut seed = 7;
    let mut runs = 0;
    for i in 0..COUNT {
        let raw = match i {
            0 => 0x444b1ae4d6e2ef51,
            1 => 0xd1b0f287ca1d5254,
            2 => 0x4735732e8c3a1f79,
            3 => 0,
            4 => 1 << 63,
            5 => f64::INFINITY.to_bits(),
            6 => f64::NEG_INFINITY.to_bits(),
            7 => 0x7fefffffffffffff,
            _ => {
                let x = (u64::from(random(&mut seed)) << 32) | u64::from(random(&mut seed));
                if i % 4 == 0 {
                    x
                } else {
                    (x & 0x800fffffffffffff) | ((1043 + (i as u64 % 1004)) << 52)
                }
            }
        };
        let x = f64::from_bits(raw);
        for (name, expected, actual) in [
            ("sin", libm::sin(x), k::base_sin(raw).unwrap()),
            ("cos", libm::cos(x), k::base_cos(raw).unwrap()),
        ] {
            assert!(
                equal_bits(expected.to_bits(), actual),
                "{name}({raw:#018x}) Rust {:#018x}, K {actual:#018x}",
                expected.to_bits()
            );
        }
        runs += 1;
    }
    println!("angles {runs} inputs each for sin and cos against libm 0.2.16");
}

fn unicode() {
    let mut count = 0;
    let mut dst = [0; 128];
    let mut context = [22, 0, 0, 0, 1, 0, 0, 1];
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = c.to_string();
        for (upper, want) in [(true, s.to_uppercase()), (false, s.to_lowercase())] {
            let n = k::base_case(s.as_bytes(), upper, &mut dst).unwrap();
            assert_eq!(n, want.len() as i64, "case U+{:04X} {upper}", c as u32);
            assert_eq!(
                &dst[..n as usize],
                want.as_bytes(),
                "case U+{:04X} {upper}",
                c as u32
            );
        }
        let want = format!("Trap(Constraint({s:?})) in derive \"d\"");
        let n = k::ce_chain(&context, b"d", s.as_bytes(), true, &mut dst).unwrap();
        assert_eq!(n as usize, want.len(), "debug U+{:04X}", c as u32);
        assert_eq!(
            &dst[..n as usize],
            want.as_bytes(),
            "debug U+{:04X}",
            c as u32
        );
        count += 1;
    }
    context[0] = 21;
    context[1] = u64::from(u32::MAX);
    let n = k::ce_chain(&context, b"d", b"", true, &mut dst).unwrap();
    assert!(std::str::from_utf8(&dst[..n as usize])
        .unwrap()
        .contains("Some(4294967295)"));
    println!("unicode {count} scalars each for lowercase, uppercase and Debug");
}

fn instruction(bytes: &[u8]) {
    let mut r = Reader::new(bytes);
    let reference = ce::instruction(&mut r);
    let mut args = [0; 4];
    let end = k::ce_instruction(bytes, 0, &mut args).unwrap();
    let mut pos = 0;
    if let Some(&op) = bytes.first() {
        pos = 1;
        let mut offset = 0;
        loop {
            let n = k::ce_operand_width(op.into(), offset).unwrap();
            if n == 0 || n as usize > bytes.len() - pos {
                break;
            }
            pos += n as usize;
            offset += n;
        }
    }
    assert_eq!(pos, r.position(), "cursor {bytes:02x?}");
    match reference {
        Ok((op, want)) => {
            assert_eq!(end as usize, pos, "instruction {bytes:02x?}");
            assert_eq!(
                args,
                [op as u64, want[0], want[1], want[2]],
                "operands {bytes:02x?}"
            );
        }
        Err(ce::Trap::Malformed { pc: 0 }) => assert_eq!(end, u32::MAX, "instruction {bytes:02x?}"),
        Err(e) => panic!("instruction {bytes:02x?} {e:?}"),
    }
}

fn wire() {
    let mut steps = [0; 128];
    let mut dst = [0; 8192];
    let mut seed = 301;
    let mut stream = Vec::new();
    let mut refused = 0;
    let mut lower_codes = [0usize; 7];
    let mut cases = 0;
    for i in 0..COUNT {
        stream.clear();
        if i < 9216 {
            stream.push((i % 256) as u8);
            stream.resize(1 + i / 256 % 12, [0, 0xff, 0x55][i / 3072]);
        } else if i % 29 != 0 {
            let ops = 1 + random(&mut seed) % 5;
            for _ in 0..ops {
                let op = if i % 7 == 0 {
                    random(&mut seed) as u8
                } else {
                    (random(&mut seed) % 61) as u8
                };
                stream.push(op);
                if let Some(code) = exact_plan::Opcode::from_wire(op) {
                    for operand in code.operands() {
                        use exact_plan::Operand::*;
                        let n = match operand {
                            U8 | Enum(_) => 1,
                            U16 => 2,
                            F64 => 8,
                            _ => 4,
                        };
                        let word = match random(&mut seed) % 8 {
                            0 => 0,
                            1 => 0xffffff,
                            2 => 0x1000000,
                            3 => u64::MAX,
                            4 => u64::from(random(&mut seed) % 64),
                            _ => {
                                (u64::from(random(&mut seed)) << 32) | u64::from(random(&mut seed))
                            }
                        };
                        stream.extend_from_slice(&word.to_le_bytes()[..n]);
                    }
                }
            }
            if i % 5 == 0 {
                stream.truncate(random(&mut seed) as usize % (stream.len() + 1));
            }
            if i % 3 == 0 {
                stream.push(40);
            }
        }
        instruction(&stream);
        assert_eq!(
            k::base_validate(&stream).unwrap() as usize == stream.len(),
            std::str::from_utf8(&stream).is_ok(),
            "UTF-8 {stream:x?}"
        );
        let linked = ce::linked_body(&stream);
        let result = k::ce_linked_body(&stream, &mut steps, &mut dst).unwrap();
        let n = result as u32 as usize;
        let want = match linked {
            Ok(x) => {
                assert_eq!(result >> 32, 0, "link {stream:x?}");
                x
            }
            Err(e) => {
                refused += 1;
                assert_eq!(result >> 32, 1, "link {stream:x?}");
                e
            }
        };
        assert_eq!(n, want.len(), "link {stream:x?} {want}");
        assert_eq!(&dst[..n], want.as_bytes(), "link {stream:x?}");
        let code = k::ce_lower(&stream, &mut steps).unwrap();
        match ce::lower(&stream) {
            Ok(v) => {
                assert_eq!(code, v.len() as u64, "lower {stream:x?}");
                for (j, s) in v.iter().enumerate() {
                    assert_eq!(
                        (steps[j * 2] >> 32, steps[j * 2 + 1]),
                        (s.pc as u64, s.operand),
                        "step {j} {stream:x?}"
                    );
                }
            }
            Err(e) => {
                // R6: the refusal K reports is the one Rust reports, code and value.
                let (want_code, want_value) = lower_refusal(&e);
                assert_eq!(code >> 32, want_code, "lower {stream:x?} {e}");
                if let Some(v) = want_value {
                    assert_eq!(code as u32 as u64, v, "lower {stream:x?} {e}");
                }
                lower_codes[want_code as usize] += 1;
            }
        }
        cases += 1;
    }
    assert!(lower_codes[1..].iter().all(|&n| n > 0), "every lower refusal reached: {lower_codes:?}");
    println!("wire {cases} inputs each for instruction, lower, linked_body and UTF-8, {refused} link refusals, lower refusals by code {lower_codes:?}");
}

/// The K lower result code (and value, where the text carries one) for a Rust
/// `lower` error: 1 Malformed at pc, 2 roster operand, 3 stdlib name,
/// 4 send operand range, 5 backward jump at pc, 6 invalid jump target.
fn lower_refusal(e: &str) -> (u64, Option<u64>) {
    let number = |rest: &str| Some(rest.parse::<u64>().unwrap_or_else(|_| panic!("lower error {e}")));
    if let Some(rest) = e.strip_prefix("Malformed { pc: ").and_then(|r| r.strip_suffix(" }")) {
        (1, number(rest))
    } else if e == "invalid roster operand" {
        (2, None)
    } else if e.starts_with("stdlib.") {
        (3, None)
    } else if e == "send.operand-range" {
        (4, None)
    } else if let Some(rest) = e.strip_prefix("backward jump at ") {
        (5, number(rest))
    } else if let Some(rest) = e.strip_prefix("invalid jump target ") {
        (6, number(rest))
    } else {
        panic!("unclassified lower error {e}")
    }
}

struct Host;
impl ce::Scope for Host {
    fn slot(&mut self, _: SlotsId, _: usize) -> Result<Value, ce::Trap> {
        unreachable!()
    }
    fn executable(&self, _: u32) -> Option<std::rc::Rc<[ce::Step]>> {
        None
    }
    fn cut(&self, _: Option<u32>) -> Option<u16> {
        None
    }
}

fn encode(v: &Value, b: &mut Vec<u8>) {
    let word = |b: &mut Vec<u8>, n: usize| b.extend(u32::try_from(n).unwrap().to_le_bytes());
    match v {
        Value::Number(x) => {
            b.push(0);
            b.extend(x.to_bits().to_le_bytes())
        }
        Value::Bool(x) => b.extend([1, u8::from(*x)]),
        Value::Option(None) => b.push(3),
        Value::Unit => b.push(4),
        Value::Option(Some(x)) => {
            b.push(5);
            encode(x, b)
        }
        Value::List(xs) | Value::Record(xs) => {
            b.push(if matches!(v, Value::List(_)) { 14 } else { 13 });
            word(b, xs.len());
            for x in xs.iter() {
                encode(x, b)
            }
        }
        _ => {
            let s = v.as_str().unwrap();
            b.push(2);
            word(b, s.len());
            b.extend(s.as_bytes())
        }
    }
}

fn decimal(i: usize, seed: &mut u64) -> String {
    let ws = ["", " ", "\t\n", "\u{feff}", "\u{a0}", "\u{85}", "\u{2007}"];
    let mut s = ws[random(seed) as usize % ws.len()].to_owned();
    if i % 3 == 0 {
        s.push(if i % 2 == 0 { '+' } else { '-' });
    }
    let a = random(seed);
    let b = random(seed);
    match i % 16 {
        0 => s.push_str(
            [
                "",
                "NaN",
                "inf",
                "1_0",
                "0x10",
                "-0",
                "\u{0}",
                "1.e+",
                "12e99999",
                ".",
                "4.94e-324",
                "∞",
            ][a as usize % 12],
        ),
        1 => s.push_str(&format!(".{a}e-{}", b % 400)),
        2 => s.push_str(&format!("{a}.")),
        3 => s.push_str(&format!(
            "0.{}{b}e{}",
            "0".repeat((a % 48) as usize),
            a % 48
        )),
        4 => s.push_str(&format!("{}.{b}E+{}", a, b % 325)),
        5 => s.push_str(&format!("{}e{}x", a, b)),
        6 => s.push_str(&format!("{}.{}", a, b)),
        7 => s.push_str(&format!("{}{}", a, b)),
        8 => s.push_str(&format!("{a}e-{}", b % 400)),
        9 => s.push_str(&format!(
            "{:e}",
            f64::from_bits(((a as u64) << 32) | u64::from(b))
        )),
        _ => {
            for _ in 0..a % 25 {
                s.push(b"0123456789+-.eE 90x\t"[(random(seed) % 20) as usize] as char)
            }
        }
    }
    s.push_str(ws[random(seed) as usize % ws.len()]);
    s
}

fn parse_numbers() {
    let wire = [38, 0, 0, 33, 45, 40];
    let steps = ce::lower(&wire).unwrap();
    let mut code = [0; 6];
    assert_eq!(k::ce_lower(&wire, &mut code).unwrap(), 3);
    let p = Plan::default();
    let mut seed = 713;
    let mut h = vec![0; 160000];
    let mut tmp = vec![0; 160000];
    let mut reply = vec![];
    let mut rejected = 0;
    let mut cases = 0;
    for i in 0..COUNT {
        let s = match i {
            0 => format!("0.{}1e70000", "0".repeat(70000)),
            1 => "9".repeat(1000),
            _ => decimal(i, &mut seed),
        };
        let locals = [Value::str(&s)];
        let want = ce::run_with_locals(&steps, &p, &mut Host, &locals).unwrap();
        reply.clear();
        reply.extend([14, 1, 0, 0, 0]);
        encode(&locals[0], &mut reply);
        let mut state = [0; 21];
        state[1] = 3;
        let status = k::ce_drive(
            &code,
            &[0; 24],
            &reply,
            &mut state,
            &mut [0; 64],
            &mut h,
            &mut tmp,
            &mut [0; 16],
            &mut [0; 16],
            &mut [0; 16],
        )
        .unwrap();
        assert_eq!(status, 0, "parseNumber input {i} {s:?}");
        let actual = &h[state[12] as usize..state[13] as usize];
        reply.clear();
        encode(&want, &mut reply);
        if matches!(want, Value::Option(None)) {
            rejected += 1;
        }
        assert_eq!(actual, reply, "parseNumber input {i} {s:?}");
        cases += 1;
    }
    println!("parseNumber {cases} inputs, {rejected} refusals");
}

// Date strings reach two readers: the day key of calendarDiff and the ISO day
// of formatDate. Each input is composed from the grammar YYYY-MM-DD with
// boundary fields, wrong separators, non-ASCII digits and wrong lengths.
fn date_text(seed: &mut u64) -> String {
    let r = random(seed);
    let pick = |seed: &mut u64, xs: &[&str]| xs[random(seed) as usize % xs.len()].to_owned();
    let year = match r % 6 {
        0 => pick(seed, &["0000", "0001", "9999", "1970", "2000", "1900", "2400", "2100"]),
        1 => format!("{:04}", random(seed) % 10000),
        2 => pick(seed, &["", "1", "999", "10000", "+2020", "-001", "２０２０", "20a0", " 202"]),
        _ => format!("{:04}", 1600 + random(seed) % 900),
    };
    let month = match random(seed) % 5 {
        0 => pick(seed, &["00", "13", "1", "001", "0x", "１２", "-1", "+1"]),
        _ => format!("{:02}", 1 + random(seed) % 12),
    };
    let day = match random(seed) % 5 {
        0 => pick(seed, &["00", "28", "29", "30", "31", "32", "1", "001", " 1", "3\u{0}"]),
        _ => format!("{:02}", 1 + random(seed) % 31),
    };
    let sep = |seed: &mut u64| {
        if random(seed) % 40 == 0 {
            pick(seed, &["", "/", "--", " ", "\u{2010}", "_"])
        } else {
            "-".to_owned()
        }
    };
    let mut s = format!("{year}{}{month}{}{day}", sep(seed), sep(seed));
    match random(seed) % 30 {
        0 => s.push_str(&pick(seed, &["T00:00", "Z", " ", "\n", "0", "é"])),
        1 => s.insert(0, ' '),
        2 => {
            let mut cut = random(seed) as usize % (s.len() + 1);
            while !s.is_char_boundary(cut) {
                cut -= 1;
            }
            s.truncate(cut)
        }
        _ => {}
    }
    s
}

pub fn dates() {
    let calendar = [38, 0, 0, 38, 1, 0, 38, 2, 0, 33, exact_plan::Stdlib::CalendarDiff as u8, 40];
    let format = [38, 0, 0, 38, 1, 0, 38, 2, 0, 38, 3, 0, 33, exact_plan::Stdlib::FormatDate as u8, 40];
    let programs = [&calendar[..], &format[..]].map(|wire| {
        let steps = ce::lower(wire).unwrap();
        let mut code = vec![0; 2 * steps.len()];
        let n = k::ce_lower(wire, &mut code).unwrap();
        assert_eq!(n as usize, steps.len());
        (steps, code)
    });
    let p = Plan::default();
    let mut seed = 1931;
    let mut h = vec![0; 4096];
    let mut tmp = vec![0; 4096];
    let mut reply = vec![];
    let mut cases = 0;
    let mut refused = 0;
    let mut accepted = [0; 2];
    let offsets = [0.0, 1080.0, -1080.0, 1081.0, -1081.0, 0.5, -0.0, f64::NAN, 59.0, -720.0];
    let styles = ["medium", "month-year", "month-day", "iso"];
    for i in 0..COUNT {
        let first = date_text(&mut seed);
        let (steps, code, locals) = if i % 2 == 0 {
            let unit = if random(&mut seed) % 2 == 0 { "years" } else { "months" };
            let (a, b) = if i % 6 == 0 {
                (first.clone(), first.clone())
            } else {
                (first, date_text(&mut seed))
            };
            let (steps, code) = &programs[0];
            (steps, code, vec![Value::str(&a), Value::str(&b), Value::str(unit)])
        } else {
            let offset = if i % 5 == 1 {
                f64::from(random(&mut seed) % 2400) - 1200.0
            } else {
                offsets[random(&mut seed) as usize % offsets.len()]
            };
            let style = styles[random(&mut seed) as usize % styles.len()];
            let (steps, code) = &programs[1];
            (steps, code, vec![Value::str(&first), Value::Number(offset), Value::str(style), Value::str("")])
        };
        let want = ce::run_with_locals(steps, &p, &mut Host, &locals).unwrap();
        reply.clear();
        reply.push(14);
        reply.extend(u32::try_from(locals.len()).unwrap().to_le_bytes());
        for v in &locals {
            encode(v, &mut reply);
        }
        let mut state = [0; 21];
        state[1] = steps.len() as u64;
        let status = k::ce_drive(
            code,
            &[0; 24],
            &reply,
            &mut state,
            &mut [0; 64],
            &mut h,
            &mut tmp,
            &mut [0; 16],
            &mut [0; 16],
            &mut [0; 16],
        )
        .unwrap();
        assert_eq!(status, 0, "date input {i} {locals:?}");
        let actual = &h[state[12] as usize..state[13] as usize];
        reply.clear();
        encode(&want, &mut reply);
        if matches!(want, Value::Option(None)) || want.as_str() == Some("") {
            refused += 1;
        } else {
            accepted[i % 2] += 1;
        }
        assert_eq!(actual, reply, "date input {i} {locals:?} Rust {want:?}");
        cases += 1;
    }
    assert!(accepted.iter().all(|&n| n > 100_000), "{accepted:?}");
    println!(
        "dates {cases} inputs, {refused} refusals, {} calendarDiff and {} formatDate answers",
        accepted[0], accepted[1]
    );
}

fn props() {
    let mut seed = 399;
    let mut src = vec![];
    let mut dst = [0; 4096];
    let mut text = [0; 4096];
    let mut scratch = [0; 4096];
    let mut cases = 0;
    let mut refused = 0;
    for i in 0..COUNT {
        let r = random(&mut seed);
        let key = match i % 10 {
            0 => r"\uD83D\uDE03".into(),
            1 => r"\ud800".into(),
            2 => r#"\n\""#.into(),
            3 => "\0".into(),
            4 => r"\udfff".into(),
            5 => "".into(),
            6 => "α".into(),
            7 => "\u{1f}".into(),
            8 => " ".into(),
            _ => format!("k{r}"),
        };
        let mut json = match i % 13 {
            0 => format!(r#"{{"r":[["{key}",null]]}}"#),
            1 => format!(r#"{{"l": [true, false, "{key}", -{r}.1e-2]}}"#),
            2 => format!(r#"{{"r":[],"\u0072":[["{key}",{{}}]]}}"#),
            3 => format!(r#"{{"l": {r}, "l":{{"o":null}}}}"#),
            4 => {
                let n = (r % 68) as usize;
                format!("{}null{}", "[".repeat(n), "]".repeat(n))
            }
            5 => format!("\"{key}\""),
            6 => format!(" \n{{\"o\":{{\"r\":[[\"{}\",{{}}]]}}}}\r\t", key),
            7 => decimal(i / 13, &mut seed),
            8 => format!(r#"{{"l":{{"r":[["{key}",false]]}}}}"#),
            9 => format!("[{r},null,true,false]"),
            10 => format!(r#"{{"r":[["{key}",0],[],null]}}"#),
            11 => format!(r#"{{"l":{{"r":null}},"x":{r}}}"#),
            _ => [
                "", "[1,]", "{}", "{", "null", "[]", "tru", "[[]]", "[null]", "01", "true", "false",
            ][r as usize % 12]
                .into(),
        };
        if r % 7 == 0 && !json.is_empty() {
            let at = (random(&mut seed) as usize) % json.len();
            if json.is_char_boundary(at) {
                if i % 2 == 0 {
                    json.truncate(at)
                } else {
                    json.insert(at, ['\n', '\\', ']', ',', '\u{1}'][i % 5]);
                }
            }
        }
        let v = match i % 7 {
            0 => Value::record(vec![Value::str("v")]),
            1 => Value::list(vec![Value::some(Value::Bool(true))]),
            2 => Value::Number((r as f64) / 2.0),
            3 => Value::list(vec![Value::record(vec![Value::str(&key)])]),
            4 => Value::str(&key),
            5 => Value::some(Value::record(vec![Value::Number(1.0)])),
            _ => Value::Bool(false),
        };
        let values = [Value::list(vec![Value::str("k"), Value::str(&json)]), v];
        let expected = ce::native_props::serialize(&values);
        src.clear();
        src.extend([14, 2, 0, 0, 0]);
        for x in &values {
            encode(x, &mut src);
        }
        let n = k::ce_serialize(&src, &mut dst, &mut text, &mut scratch)
            .unwrap_or_else(|e| panic!("props {i} {json:?} {e:?}"));
        if n == u32::MAX {
            refused += 1;
        }
        let got = if n == u32::MAX {
            None
        } else {
            Some(std::str::from_utf8(&dst[..n as usize]).unwrap())
        };
        assert_eq!(
            got,
            expected.as_deref(),
            "props {i} schema {json:?}, values {values:?}"
        );
        cases += 1;
    }
    println!("native_props {cases} inputs, {refused} refusals");
}

pub fn run() {
    angles();
    unicode();
    wire();
    parse_numbers();
    dates();
    props();
}
