//! [inferred] Independent arms, exact projection equality, reproducible mutations and directed contract cases.
use crate::{Arm, Engine, MAX_DEPTH, padded};
use std::{fs, path::Path};

struct Checker {
    converter: crate::conversion::Converter,
    cases: usize,
    calls: usize,
    failures: Vec<String>,
}
impl Checker {
    fn case(&mut self, label: &str, input: &[u8], expected: Option<bool>) {
        self.cases += 1;
        // Rotate misalignment and change every padding byte between repetitions.
        for padding in 0..3 {
            let alignment = (self.cases * 7 + padding * 31) % 64;
            let buf = padded(
                input,
                match padding {
                    0 => 0,
                    1 => u64::MAX,
                    _ => 0xfefe_1234_dead_beef,
                },
                alignment,
            );
            let src = &buf[alignment..];
            let tail = src[input.len()..].to_vec();
            for tier in 1..=3 {
                let mut baseline: Option<(bool, Vec<u8>)> = None;
                for arm in Arm::ALL {
                    if !arm.supports(tier) {
                        continue;
                    }
                    let mut e = Engine::new(arm, tier, input.len());
                    e.set_converter(self.converter);
                    let valid = e.run(src, input.len(), 0);
                    self.calls += 1;
                    let projection = if valid { e.projection() } else { vec![] };
                    if valid
                        && matches!(arm, Arm::Words | Arm::WordsSeparate)
                        && e.w.indexes[e.w.nindex] != input.len() as u32
                    {
                        self.failure(format!("{label}: {} sentinel mismatch", arm.name()));
                    }
                    if tier != 2 && expected.is_some_and(|v| v != valid) {
                        self.failure(format!(
                            "{label}: tier {tier} {} expected {expected:?}, got {valid} ({})",
                            arm.name(),
                            e.error()
                        ));
                    }
                    if let Some((v, p)) = &baseline {
                        if valid != *v || (valid && projection != *p) {
                            let offset = p
                                .iter()
                                .zip(&projection)
                                .position(|(a, b)| a != b)
                                .unwrap_or(p.len().min(projection.len()));
                            self.failure(format!("{label}: tier {tier} {} disagreement, a={v} arm={valid}, projection lengths {}/{}, first offset {offset}; {}",
                                arm.name(),p.len(),projection.len(),e.error()));
                        }
                    } else {
                        baseline = Some((valid, projection));
                    }
                }
            }
            if &src[..input.len()] != input || src[input.len()..] != tail {
                self.failure(format!("{label}: input or padding was modified"));
            }
        }
    }
    fn failure(&mut self, message: String) {
        if self.failures.len() < 100 {
            eprintln!("{message}");
        }
        self.failures.push(message);
    }
}
fn random(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}
// [inferred] Shared enumeration keeps exported spec cases identical to the existing differential.
pub fn for_each_case(
    list: &str,
    mut case: impl FnMut(&str, &[u8], Option<bool>),
) -> Result<usize, String> {
    for (s, valid) in [
        ("null", true),
        ("true", true),
        ("0", true),
        ("-0", true),
        ("1.0", true),
        ("{\"x\":1,\"x\":2}", true),
        ("[\"\\u0000\",\"\\udbff\\udfff\"]", true),
        ("", false),
        (" ", false),
        ("01", false),
        ("+1", false),
        ("1.", false),
        (".1", false),
        ("1e", false),
        ("falsy", false),
        ("[1,]", false),
        ("{\"x\":}", false),
        ("{}{}", false),
        ("\"\\ud800\"", false),
        ("\"\\udfff\"", false),
        ("18446744073709551615", true),
        ("18446744073709551616", false),
        ("-9223372036854775808", true),
        ("-9223372036854775809", false),
        ("1.7976931348623157e308", true),
        ("1.7976931348623159e308", false),
        ("1e-99999999999999999999999999", true),
        ("0e99999999999999999999999999999", true),
        ("1e99999999999999999999999999999", false),
        ("\u{feff}{}", false),
    ] {
        case("directed", s.as_bytes(), Some(valid));
    }
    for depth in [
        1,
        2,
        31,
        32,
        127,
        255,
        1022,
        1023,
        MAX_DEPTH,
        MAX_DEPTH + 1,
        2048,
    ] {
        let s = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
        case(
            &format!("depth-{depth}"),
            s.as_bytes(),
            Some(depth <= MAX_DEPTH),
        );
    }
    let mut midpoint = crate::parser::OVERFLOW.to_vec();
    midpoint.extend(b".0");
    case("exact-overflow-midpoint", &midpoint, Some(false));
    let mut below = crate::parser::OVERFLOW.to_vec();
    *below.last_mut().unwrap() -= 1;
    below.extend(b".0");
    case("one-below-overflow-midpoint", &below, Some(true));
    for s in [
        "4.9406564584124654e-324",
        "2.4703282292062327e-324",
        "-0.0",
        "-0e0",
        "18446744073709551616.0",
        "9223372036854775808.0",
        "1.00000000000000011102230246251565404236316680908203125",
    ] {
        case("rounding-edges", s.as_bytes(), Some(true));
    }
    let long = format!("0.{}1e1000000", "0".repeat(999_999));
    case("cancelling-long-exponent", long.as_bytes(), Some(true));
    for bytes in [
        vec![0xc0, 0xaf],
        vec![0xed, 0xa0, 0x80],
        vec![0xf4, 0x90, 0x80, 0x80],
        vec![0xff],
        vec![0x80],
    ] {
        for offset in [0, 1, 14, 15, 16, 31, 63, 64, 65] {
            let mut s = vec![b'"'];
            s.extend(vec![b'a'; offset]);
            s.extend(&bytes);
            s.push(b'"');
            case("invalid-utf8-in-string", &s, Some(false));
        }
    }
    let contents = fs::read_to_string(list).map_err(|e| format!("{list}: {e}"))?;
    let paths: Vec<_> = contents.lines().filter(|s| !s.is_empty()).collect();
    for (file_number, path) in paths.iter().enumerate() {
        let bytes = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        case(path, &bytes, None);
        // Content-based mutations use parity files and conformance files only.
        // Held-out corpus files are checked unchanged, and never fed into mutation/tuning decisions.
        let name = Path::new(path).file_name().unwrap().to_str().unwrap();
        let parity = [
            "twitter.json",
            "citm_catalog.json",
            "canada.json",
            "gsoc-2018.json",
            "github_events.json",
            "mesh.json",
            "numbers.json",
            "update-center.json",
            "marine_ik.json",
            "instruments.json",
        ]
        .contains(&name);
        if parity || path.contains("/jsonchecker/") {
            for n in [0, 1, bytes.len() / 2, bytes.len().saturating_sub(1)] {
                case("truncation", &bytes[..n.min(bytes.len())], None);
            }
            if !bytes.is_empty() {
                for (position, mask) in [(0, 0x80), (bytes.len() / 2, 1), (bytes.len() - 1, 0xff)] {
                    let mut flip = bytes.clone();
                    flip[position] ^= mask;
                    case("single-byte-flip", &flip, None);
                }
            }
        }
        if file_number % 100 == 0 {
            eprintln!("enumerated {file_number}/{} corpus files", paths.len());
        }
    }
    let mut state = 0x1234_5678_9abc_def0;
    for fixture in [
        b"{\"a\":[1,true,null,\"x\\u1234\"]}".as_slice(),
        b"[\"\\ud83d\\ude03\",-1.25e-9]",
    ] {
        for n in 0..fixture.len() {
            case("all-small-truncations", &fixture[..n], Some(false));
        }
        for position in 0..fixture.len() {
            for byte in 0..=255 {
                let mut mutation = fixture.to_vec();
                mutation[position] = byte;
                case("exhaustive-small-byte-flip", &mutation, None);
            }
        }
    }
    for i in 0..3000 {
        let n = (random(&mut state) % 128) as usize;
        let mut bytes = Vec::with_capacity(n);
        for _ in 0..n {
            bytes.push((random(&mut state) >> 32) as u8);
        }
        case("random-bytes", &bytes, None);
        let number = format!(
            "{}{}.{}e{}{}",
            if i % 2 == 0 { "-" } else { "" },
            random(&mut state) % 10_000_000,
            random(&mut state) % 10_000_000,
            if i % 3 == 0 { "-" } else { "" },
            random(&mut state) % 500
        );
        case("random-number", number.as_bytes(), None);
        if i < 1000 {
            let structured = format!(
                "{{\"a\":[{},\"\\ud83d\\ude03\",true,null],\"a\":{{\"\\u0000\":{}}}}}",
                random(&mut state) % 1_000_000,
                random(&mut state) % 1_000_000
            );
            case("generated-structured", structured.as_bytes(), Some(true));
        }
    }
    Ok(paths.len())
}

pub fn run(list: &str) -> Result<(), String> {
    run_with_converter(list, crate::conversion::Converter::default())
}
pub fn run_with_converter(
    list: &str,
    converter: crate::conversion::Converter,
) -> Result<(), String> {
    let mut c = Checker {
        converter,
        cases: 0,
        calls: 0,
        failures: vec![],
    };
    let files = for_each_case(list, |label, input, expected| {
        c.case(label, input, expected)
    })?;
    println!(
        "{{\"cases\":{},\"calls\":{},\"files\":{},\"failures\":{},\"padding_patterns\":3,\"alignment_modulus\":64}}",
        c.cases,
        c.calls,
        files,
        c.failures.len()
    );
    if c.failures.is_empty() {
        Ok(())
    } else {
        Err(format!("{} differential failures", c.failures.len()))
    }
}
