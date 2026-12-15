use exact_num as pin;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::Mutex;

#[path = "tests.rs"]
mod tests;
mod text_tests;

static CASES: Mutex<Option<BufWriter<File>>> = Mutex::new(None);
static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn case(kind: u32, param: u32, a: u64, b: u64, s: &str) {
    assert!(
        k::num_case(kind, param, a, b, s.as_bytes()).unwrap(),
        "kind {kind} param {param} {a:x} {b:x} {s:?}"
    );
    COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut lock = CASES.lock().unwrap();
    let w = lock.as_mut().unwrap();
    w.write_all(&kind.to_le_bytes()).unwrap();
    w.write_all(&param.to_le_bytes()).unwrap();
    w.write_all(&a.to_le_bytes()).unwrap();
    w.write_all(&b.to_le_bytes()).unwrap();
    w.write_all(&(s.len() as u32).to_le_bytes()).unwrap();
    w.write_all(s.as_bytes()).unwrap();
}

fn parse_case(s: &str) {
    let wide = pin::parse_f64(s);
    let narrow = pin::parse_f32(s);
    assert_eq!(wide.is_ok(), narrow.is_ok());
    let status = if s.is_empty() {
        1
    } else if wide.is_err() {
        2
    } else {
        0
    };
    case(
        0,
        status,
        wide.unwrap_or_default().to_bits(),
        narrow.unwrap_or_default().to_bits() as u64,
        s,
    );
    if status != 0 {
        let err = pin::parse_f32(s).unwrap_err();
        for (style, expected) in [err.to_string(), format!("{err:?}")]
            .into_iter()
            .enumerate()
        {
            let mut dst = [0; 64];
            let w = k::num_error(&mut dst, status, style as u32, 0, u32::MAX, 0, 32).unwrap();
            assert_eq!(w.status, 0);
            assert_eq!(&dst[..w.end as usize], expected.as_bytes());
        }
    }
}

fn css(s: &str) {
    assert_eq!(
        k::num_is_css_number(s.as_bytes()).unwrap(),
        pin::is_css_number(s),
        "{s:?}"
    );
    for (v, expect) in [
        (
            k::num_css_f64(s.as_bytes()).unwrap(),
            pin::css_f64(s).map(f64::to_bits),
        ),
        (
            k::num_css_f32(s.as_bytes()).unwrap(),
            pin::css_f32(s).map(|x| x.to_bits() as u64),
        ),
        (
            k::num_css_percent(s.as_bytes()).unwrap(),
            pin::css_percent(s).map(f64::to_bits),
        ),
    ] {
        assert_eq!(
            (v.status, v.bits),
            expect.map_or((2, 0), |bits| (0, bits)),
            "{s:?}"
        );
    }
}

fn main() {
    *CASES.lock().unwrap() = Some(BufWriter::new(File::create("cases.bin").unwrap()));
    let mut seed = 0x355122817u64;
    let alphabet = b"09.8eE+-x1 ";
    for i in 0..10000 {
        let mut s = String::new();
        for _ in 0..i % 16 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            s.push(alphabet[(seed >> 32) as usize % alphabet.len()] as char);
        }
        css(&s);
        css(&format!("{s}%"));
        for f in [f32::from_bits(seed as u32), (seed as i32) as f32 / 100.] {
            let p = k::num_roundtrip_basis_points(f.to_bits()).unwrap();
            assert_eq!(p.present.then_some(p.value), pin::roundtrip_basis_points(f));
        }
    }
    for s in ["", "x"] {
        let err = pin::parse_f64(s).unwrap_err();
        for (style, expected) in [
            (0, format!("{err:>30}")),
            (1, format!("{err:?}")),
            (2, format!("{err:#?}")),
        ] {
            let mut dst = [0; 64];
            let w = k::num_error(
                &mut dst,
                if s.is_empty() { 1 } else { 2 },
                style,
                30,
                u32::MAX,
                1,
                32,
            )
            .unwrap();
            assert_eq!(&dst[..w.end as usize], expected.as_bytes());
        }
    }
    println!("20000 CSS tuples and 20000 basis points passed");
    for day in (-800000..=1000).chain([i64::MAX, i64::MIN, i64::MAX - 719468, i64::MAX - 719467]) {
        let got = k::num_civil(day).unwrap();
        assert_eq!((got.year, got.month, got.day), pin::date::civil(day));
    }
    let mut buf = [0; 12];
    for (names, writer) in [
        (
            &pin::date::MONTHS[..],
            k::num_month as fn(&mut [u8], u32) -> Result<k::NumWrite, k::LaserError>,
        ),
        (&pin::date::WEEKDAYS[..], k::num_weekday),
    ] {
        for (i, name) in names.iter().enumerate() {
            let w = writer(&mut buf, i as u32).unwrap();
            assert_eq!(&buf[..w.end as usize], name.as_bytes());
        }
        assert_eq!(writer(&mut buf, names.len() as u32).unwrap().status, 2);
    }
    println!("801005 civil dates and 19 names passed");
    for v in [1e-4, 1e-5, 0.1, 1e16, 1e30, -0.0, f64::MAX, f64::NAN] {
        let f = v as f32;
        macro_rules! debug {
            ($wrapper:expr) => {
                [format!("{:?}", $wrapper), format!("{:#?}", $wrapper)]
            };
        }
        for (mode, expected) in [
            debug!(pin::Shortest(v)),
            debug!(pin::Shortest32(f)),
            debug!(pin::Exponent(v)),
            debug!(pin::Fixed(v, 7)),
            debug!(pin::ShortestDebug(v)),
        ]
        .into_iter()
        .enumerate()
        {
            for (pretty, s) in expected.into_iter().enumerate() {
                let mut buf = [0; 128];
                let bits = if mode == 1 {
                    f.to_bits() as u64
                } else {
                    v.to_bits()
                };
                let w = k::num_debug(&mut buf, bits, mode as u32, 7, pretty != 0).unwrap();
                assert_eq!(&buf[..w.end as usize], s.as_bytes(), "{s}");
            }
        }
    }
    for i in 0..20000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let v = if i % 2 == 0 {
            f64::from_bits(seed)
        } else {
            ((seed >> 11) as f64) / 4.
        };
        let mut appended = String::from("@");
        pin::push_js(v, &mut appended);
        let s = pin::js(v);
        assert_eq!(appended, format!("@{s}"));
        case(2, 0, v.to_bits(), 0, &s);
    }
    tests::run();
    text_tests::run();
    piece_tests::run();
    templates(seed);
    for v in [
        f64::MAX,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        1. / 3.,
        1e23,
        -0.0,
        0.125,
    ] {
        for frac in [7, 19, 20, 100, 324, 1074, 1100] {
            case(
                1,
                3,
                v.to_bits(),
                frac as u64,
                &pin::Fixed(v, frac).to_string(),
            );
        }
    }
    CASES.lock().unwrap().take().unwrap().flush().unwrap();
    println!(
        "{} K oracle records passed",
        COUNT.load(std::sync::atomic::Ordering::Relaxed)
    );
}

mod piece_tests;

trait Words {
    fn words(&self) -> (u64, u64);
}
macro_rules! words {
    ($tag:expr, $($ty:ty),+) => {$(
        impl Words for $ty {
            fn words(&self) -> (u64,u64) { ($tag,*self as u64) }
        }
    )+}
}
words!(3, u8, u16, u32, u64, usize);
words!(4, i32, i64, isize);
impl Words for pin::Shortest {
    fn words(&self) -> (u64, u64) {
        (5, self.0.to_bits())
    }
}
impl Words for pin::Shortest32 {
    fn words(&self) -> (u64, u64) {
        (6, self.0.to_bits() as u64)
    }
}

fn templates(mut seed: u64) {
    let alphabet = ['{', '}', '{', '}', 'x', '💬', 'λ', '\0'];
    for i in 0..5000 {
        let mut t = String::new();
        for _ in 0..i % 37 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            t.push(alphabet[(seed >> 32) as usize % alphabet.len()]);
        }
        let code = char::from_u32((seed % 0x110000) as u32).unwrap_or('é');
        let flag = seed & 1 == 0;
        let integer = seed as i64;
        let n = pin::Shortest(f64::from_bits(seed));
        let single = pin::Shortest32(f32::from_bits(seed as u32));
        let s = "🦀ü";
        let args: [&dyn pin::Piece; 7] = [&s, &code, &flag, &integer, &seed, &n, &single];
        let words = [
            0,
            s.len() as u64,
            1,
            code as u64,
            2,
            flag as u64,
            4,
            seed,
            3,
            seed,
            5,
            seed,
            6,
            seed as u32 as u64,
        ];
        if i % 2 == 0 {
            t.push_str(" {}{}{}{}{}{}{}");
        }
        let expect = pin::fill(&t, &args);
        let mut appended = "α".to_string();
        pin::fill_into(&mut appended, &t, &args);
        assert_eq!(appended, format!("α{expect}"));
        for prefix in ["", "α"] {
            let wanted = format!("{prefix}{expect}");
            let len = wanted.len();
            for cap in [len.saturating_sub(1).max(prefix.len()), len, len + 3] {
                let mut dst = vec![0xaa; cap + 1];
                dst[..prefix.len()].copy_from_slice(prefix.as_bytes());
                let w = if prefix.is_empty() {
                    k::num_fill(&mut dst[..cap], t.as_bytes(), &words, s.as_bytes())
                } else {
                    k::num_fill_into(
                        &mut dst[..cap],
                        prefix.len() as u32,
                        t.as_bytes(),
                        &words,
                        s.as_bytes(),
                    )
                }
                .unwrap();
                assert_eq!(dst[cap], 0xaa);
                assert_eq!(w.needed, len as u64);
                assert_eq!(w.status, (cap < len) as u32);
                let end = if cap < len { prefix.len() } else { len };
                assert_eq!((w.end, w.left), (end as u32, (cap - end) as u32));
                assert_eq!(&dst[..end], &wanted.as_bytes()[..end]);
                assert!(dst[len.min(cap)..].iter().all(|b| *b == 0xaa));
            }
        }
    }
    let mut dst = [0u8; 16];
    for (tag, v) in [
        (0, 2),
        (0, 1 << 32),
        (1, 0x110000),
        (2, 2),
        (6, 1 << 32),
        (7, 0),
    ] {
        assert_eq!(k::num_piece(&mut dst, 0, tag, v, &[]).unwrap().status, 2);
    }
    for i in 0..=u16::MAX {
        let bytes = i.to_le_bytes();
        let valid = std::str::from_utf8(&bytes).is_ok();
        assert_eq!(
            k::num_piece(&mut dst, 0, 0, 2, &bytes).unwrap().status == 0,
            valid
        );
        assert_eq!(
            k::num_fill(&mut dst, &bytes, &[], &[]).unwrap().status == 0,
            valid
        );
    }
    println!("30000 template writes and 131072 UTF-8 checks passed");
}
