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
}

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

fn main() {
    *CASES.lock().unwrap() = Some(BufWriter::new(File::create("cases.bin").unwrap()));
    *EXTRA.lock().unwrap() = Some(BufWriter::new(File::create("extra.lsrk").unwrap()));
    let mut seed = 0x355122817u64;
    for i in 0..10000 {
        for _ in 0..i % 16 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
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
    js_tests::run();
    diagnostics();
    for sign in ["1E1-8", "", "1e2e3"] {
        vector(format!(
            "return num_is_css_number({})=={}",
            literal(sign),
            pin::is_css_number(sign)
        ));
    }
    css("9010%");
    template_edges();
    // At 2^64 the lower rounding interval is half as wide as the upper.
    // 1e23 is exactly the upper midpoint of its nearest binary64 value.
    for v in [18446744073709551616.0f64, 1e23] {
        let expected = pin::Shortest(v).to_string();
        vector(format!(
            "return num_check_text(bits: {}, mode: 0, frac: 0, expected: {})",
            v.to_bits(),
            literal(&expected)
        ));
    }
    let v = 1.0f64 / 3.0;
    let expected = pin::Fixed(v, 24).to_string();
    vector(format!(
        "return num_check_text(bits: {}, mode: 3, frac: 24, expected: {})",
        v.to_bits(),
        literal(&expected)
    ));
    for (bits, mode, result) in [
        (0, 3, pin::Fixed(0., 0).to_string()),
        (0, 4, format!("{:?}", pin::ShortestDebug(0.))),
        (
            u32::MAX as u64,
            1,
            pin::Shortest32(f32::from_bits(u32::MAX)).to_string(),
        ),
    ] {
        vector(format!(
            "return num_check_text(bits: {bits}, mode: {mode}, frac: 0, expected: {})",
            literal(&result)
        ));
    }
    debug_vectors();
    EXTRA.lock().unwrap().take().unwrap().flush().unwrap();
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
        "{} Rust vectors harvested",
        COUNT.load(std::sync::atomic::Ordering::Relaxed)
    );
}

// Small heterogeneous fixtures travel as executable literal vectors.
// Keep the original input values, including UTF-8 offsets and prefixes.
static EXTRA: Mutex<Option<BufWriter<File>>> = Mutex::new(None);
static IDS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn literal(s: &str) -> String {
    let bytes = s.bytes().map(|b| format!("\\x{b:02x}")).collect::<String>();
    format!("b\"{bytes}\"")
}

fn vector(body: String) {
    let id = IDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    writeln!(
        EXTRA.lock().unwrap().as_mut().unwrap(),
        "\npub fn test_num_oracle_{id}() -> bool:\n\t{body}"
    )
    .unwrap();
}

fn record_js(x: f64) -> String {
    let text = pin::js(x);
    vector(format!(
        "return num_check_js(bits: {}, expected: {})",
        x.to_bits(),
        literal(&text)
    ));
    text
}

fn css(text: &str) {
    let value = pin::css_percent(text);
    vector(format!(
        "let v=num_css_percent({})\n\treturn v.status=={} and v.bits=={}",
        literal(text),
        if value.is_some() { 0 } else { 2 },
        value.unwrap_or_default().to_bits()
    ));
}

fn diagnostic(text: &str, bits: u32) -> pin::ParseFloatError {
    let err = if bits == 32 {
        pin::parse_f32(text).unwrap_err()
    } else {
        pin::parse_f64(text).unwrap_err()
    };
    for (style, width, expected) in [
        (0, 0, err.to_string()),
        (0, 30, format!("{err:>30}")),
        (1, 0, format!("{err:?}")),
        (2, 0, format!("{err:#?}")),
    ] {
        vector(format!("let e=num_parse_f{bits}({})\n\treturn num_check_error(status: e.status, style: {style}, width: {width}, expected: {})",literal(text),literal(&expected)));
    }
    if text.is_empty() {
        for (width, fill, expected) in [
            (39, '\u{80}', format!("{err:\u{80}^39}")),
            (41, ' ', format!("{err:^41}")),
            (300, '߿', format!("{err:߿^300}")),
            (39, 'ࠀ', format!("{err:ࠀ^39}")),
            (39, '𐀀', format!("{err:𐀀^39}")),
        ] {
            let len = expected.len();
            let options = format!(
                "status: 1, style: 0, width: {width}, precision: 4294967295, align: 2, fill: {}",
                fill as u32
            );
            vector(format!("var tiny: FixedArray[u8, 1]=fixed_new()\n\tlet q=num_error(edit dst: tiny.as_mut_slice(), {options})\n\tif q.status!=1 or q.needed!={len} or q.end!=0: return false\n\tvar short: FixedArray[u8, {}]=fixed_new()\n\tlet r=num_error(edit dst: short.as_mut_slice(), {options})\n\tif r.status!=1 or r.needed!={len} or r.end!=0: return false\n\tvar buf: FixedArray[u8, {len}]=fixed_new()\n\tlet w=num_error(edit dst: buf.as_mut_slice(), {options})\n\treturn num_equal(dst: buf.as_slice(), w:, expected: {})",len-1,literal(&expected)));
        }
    }
    err
}

fn diagnostics() {
    let mut parsing = vec![
        "zinfinity",
        "infinit",
        "infinitY!",
        "+infi",
        "-infinitY",
        "nanxnanx",
        "xyz",
        "+",
        "-",
        "1e2000",
        "9007199254741474e-4",
    ];
    // A 19-digit mantissa forces both widths through the reciprocal window.
    let window: Vec<_> = (1..=27)
        .map(|j| format!("1234567890123456789e-{j}"))
        .collect();
    parsing.extend(window.iter().map(String::as_str));
    for s in parsing {
        let a = pin::parse_f64(s);
        let b = pin::parse_f32(s);
        assert_eq!(a.is_ok(), b.is_ok());
        let status = if a.is_err() { 2 } else { 0 };
        vector(format!(
            "return num_check_parse(s: {}, wide: {}, narrow: {}, status: {status})",
            literal(s),
            a.unwrap_or_default().to_bits(),
            b.unwrap_or_default().to_bits()
        ));
    }
    let edge = 1e16f32.to_bits();
    for bits in [0xd87e1781, edge - 1, edge, edge + 1, 0, 0.0001f32.to_bits()] {
        let s = format!("{:?}", pin::Shortest32(f32::from_bits(bits)));
        vector(format!("var buf: FixedArray[u8, 64]=fixed_new()\n\tlet w=num_debug(edit dst: buf.as_mut_slice(), bits: {bits}, mode: 1, frac: 0, flags: 0, width: 0, precision: 4294967295, align: 1, fill: 32)\n\treturn num_equal(dst: buf.as_slice(), w:, expected: {})",literal(&s)));
    }
    for (weekday, names) in [
        (false, &pin::date::MONTHS[..]),
        (true, &pin::date::WEEKDAYS[..]),
    ] {
        for (index, name) in names.iter().enumerate() {
            let method = if weekday { "weekday" } else { "month" };
            vector(format!("var buf: FixedArray[u8, 12]=fixed_new()\n\tlet w=num_{method}(edit dst: buf.as_mut_slice(), index: {index})\n\treturn num_equal(dst: buf.as_slice(), w:, expected: {})",literal(name)));
        }
    }
    for day in [-719469, -719468, -1, 0, 11016, i64::MAX] {
        let (y, m, d) = pin::date::civil(day);
        vector(format!("let date=num_civil({day})\n\treturn date.year=={y} and date.month=={m} and date.day=={d}"));
    }
    for x in [-1.25f32, 0.0, 1.0 / 3.0, f32::INFINITY, 1.25] {
        let result = pin::roundtrip_basis_points(x);
        vector(format!(
            "let p=num_roundtrip_basis_points({})\n\treturn p.present=={} and p.value=={}",
            x.to_bits(),
            result.is_some(),
            result.unwrap_or_default()
        ));
    }
}

words!(1, char);
words!(2, bool);
macro_rules! string_word {
    ($t:ty) => {
        impl Words for $t {
            fn words(&self) -> (u64, u64) {
                (0, self.len() as u64)
            }
        }
    };
}
string_word!(&str);
string_word!(String);
string_word!(std::rc::Rc<str>);
trait Input: Words + pin::Piece {}
impl<T: Words + pin::Piece> Input for T {}

fn template(before: &str, t: &str, args: &[&dyn Input], after: &str, append: bool) {
    let mut blob = String::new();
    let mut body = String::from("var a: FixedArray[u64, 12]=fixed_new()\n\t");
    for (i, arg) in args.iter().enumerate() {
        let (tag, mut v) = arg.words();
        if tag == 0 {
            v |= (blob.len() as u64) << 32;
            arg.push_to(&mut blob);
        }
        body.push_str(&format!("a[{}]={tag}\n\ta[{}]={v}\n\t", 2 * i, 2 * i + 1));
    }
    if append {
        body.push_str(&format!("var buf: FixedArray[u8, 100]=fixed_new()\n\tlet n=num_bytes(edit dst: buf.as_mut_slice(), pos: 0, s: {})\n\tlet all=a.as_slice()\n\tlet words=all.take({})\n\tlet w=num_fill_into(edit dst: buf.as_mut_slice(), at: as_u32(n), template: {}, args: words, blob: {})\n\treturn num_equal(dst: buf.as_slice(), w:, expected: {})",literal(before),2*args.len(),literal(t),literal(&blob),literal(after)));
    } else {
        body.push_str(&format!(
            "return num_template(template: {}, args: a, count: {}, blob: {}, expected: {})",
            literal(t),
            args.len(),
            literal(&blob),
            literal(after)
        ));
    }
    vector(body);
}

macro_rules! record_text {
    ($t:expr $(,$a:expr)* $(,)?) => {{
        let result=exact_num::text!($t $(,$a)*);
        crate::template("",$t,&[$(&$a as &dyn crate::Input),*],&result,false);
        result
    }}
}
macro_rules! record_push {
    ($out:expr,$t:expr $(,$a:expr)* $(,)?) => {{
        let prior=$out.to_string();
        exact_num::push_text!($out,$t $(,$a)*);
        crate::template(&prior,$t,&[$(&$a as &dyn crate::Input),*],$out,true);
    }}
}
mod js_tests;
mod piece_tests;

fn template_edges() {
    record_text!("{x}", 7u8);
    record_text!("{}");
    record_text!("{}{}", "a", "");
    record_text!("{}", '\u{10ffff}');
    record_text!("{}", '\u{e000}');
}

// Tuple Debug forwards the outer Formatter to each field. Keep these separate
// from the binary stream so a mutation sweep can replay just text fixtures.
fn debug_vectors() {
    use pin::{Exponent, Fixed, Shortest, Shortest32, ShortestDebug};
    let none = u32::MAX;
    let emit = |bits: u64,
                mode: u32,
                frac: usize,
                flags: u32,
                width: u32,
                precision: u32,
                align: u32,
                fill: char,
                expected: String| {
        let n = expected.len();
        let options = format!("bits: {bits}, mode: {mode}, frac: {frac}, flags: {flags}, width: {width}, precision: {precision}, align: {align}, fill: {}", fill as u32);
        vector(format!("var buf: FixedArray[u8, {n}]=fixed_new()\n\tlet w=num_debug(edit dst: buf.as_mut_slice(), {options})\n\treturn num_equal(dst: buf.as_slice(), w:, expected: {})",literal(&expected)));
    };
    let one = 1f64.to_bits();
    emit(one, 0, 0, 0, 0, 2, 1, ' ', format!("{:.2?}", Shortest(1.0)));
    emit(
        one,
        0,
        0,
        1,
        0,
        none,
        1,
        ' ',
        format!("{:+?}", Shortest(1.0)),
    );
    emit(
        one,
        3,
        3,
        0,
        10,
        none,
        1,
        ' ',
        format!("{:10?}", Fixed(1.0, 3)),
    );
    emit(
        one,
        3,
        10,
        16,
        0,
        none,
        1,
        ' ',
        format!("{:x?}", Fixed(1.0, 10)),
    );
    emit(
        (-2.5f64).to_bits(),
        2,
        0,
        8,
        8,
        3,
        1,
        ' ',
        format!("{:08.3?}", Exponent(-2.5)),
    );
    emit(
        0.25f32.to_bits() as u64,
        1,
        0,
        0,
        0,
        1,
        1,
        ' ',
        format!("{:.1?}", Shortest32(0.25)),
    );
    for n in [
        0,
        9,
        10,
        15,
        16,
        0xabcdef,
        u32::MAX as usize,
        1usize << 32,
        usize::MAX,
    ] {
        let f = Fixed(0.1, n);
        let b = f.0.to_bits();
        emit(b, 3, n, 0, 0, none, 1, ' ', format!("{f:?}"));
        emit(b, 3, n, 45, 10, none, 1, ' ', format!("{f:+#010X?}"));
        emit(b, 3, n, 16, 8, 0, 2, '🎯', format!("{f:🎯^8.0x?}"));
    }
    for x in [
        0.0,
        -0.0,
        -1.625,
        1e-9,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ] {
        let b = x.to_bits();
        emit(
            b,
            3,
            27,
            1,
            10,
            2,
            0,
            'λ',
            format!("{:λ<+10.2?}", Fixed(x, 27)),
        );
        emit(b, 0, 0, 9, 9, 0, 1, ' ', format!("{:+09.0?}", Shortest(x)));
        emit(
            b,
            4,
            0,
            13,
            9,
            2,
            1,
            ' ',
            format!("{:+#09.2?}", ShortestDebug(x)),
        );
    }
    emit(
        one,
        3,
        14,
        20,
        7,
        none,
        2,
        '\n',
        format!("{:\n^#7x?}", Fixed(1.0, 14)),
    );
    emit(
        one,
        2,
        0,
        0,
        0,
        1074,
        1,
        ' ',
        format!("{:.1074?}", Exponent(1.0)),
    );
    emit(
        one,
        2,
        0,
        0,
        0,
        1075,
        1,
        ' ',
        format!("{:.1075?}", Exponent(1.0)),
    );
}
