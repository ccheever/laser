// @ref LLP 0041.000#trial-rules — declarations are checked even without uses.
use crate::*;
use std::collections::BTreeMap;

fn reject(source: &str, code: &str) {
    let m = elaborate_source("bad", source);
    assert_eq!(m.diagnostics.len(), 1, "{source} {:?}", m.diagnostics);
    assert_eq!(m.diagnostics[0].code, code, "{source} {:?}", m.diagnostics);
    assert!(m.has_errors());
}

#[test]
fn invalid_constants_have_one_root_cause() {
    for init in [
        "bool = 7",
        "u32 = true",
        "f64 = 3",
        "f64 = true",
        "u8 = 256",
        "u32 = -1",
        "u32 = b'a'",
        "u32 = b\"hi\"",
        "Slice[u32] = b\"hi\"",
        "u32 = (4294967295 + 1) - 1",
        "i32 = -(-(2147483648))",
        "u64 = 18446744073709551615 * 18446744073709551615",
        "i32 = -2147483648 % (-1)",
        "i64 = -9223372036854775808 / (-1)",
        "i32 = 1 / 0",
        "u8 = 2 % 0",
        "u8 = 1 << 8",
        "u32 = 1 << 32",
        "u64 = 1 << 65",
        "i32 = 1 << (-1)",
        "u8 = 1 << (255 + 1)",
        "u32 = 1 << (17 + 16)",
        "u64 = 1 << 4294967296",
        "u8 = b'a' + b'b'",
        "bool = false && 1",
    ] {
        reject(&format!("const BAD: {init}\n"), "LSR0114");
    }
    reject("const BAD: i64 = 8 >> 1\n", "LSR0117");
    reject(
        "const BAD: u8 = 256\nfn get() -> u8 { return BAD }\n",
        "LSR0114",
    );
    reject("const A: u64 = 1\nconst B: u8 = A\n", "LSR0114");
    reject(
        "const A: u64 = 4294967296\nconst B: u32 = 1 << (A)\n",
        "LSR0114",
    );
}

#[test]
fn integer_folds_keep_fixed_width() {
    let m = elaborate_source(
        "good",
        r#"
const COUNT: u64 = 31
const BIT: i32 = 1 << (COUNT)
const LOW: i64 = -(9223372036854775808)
const LAST: u64 = 18446744073709551615
const PRODUCT: u64 = LAST *% LAST
const CHAR: u8 = b'A'
const LUT: Slice[u8] = b"ab"
const MASK: u8 = ~0
const TOP: u64 = 1 << 63
"#,
    );
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    for (i, v) in [
        (1, -2147483648),
        (2, -9223372036854775808),
        (4, 1),
        (7, 255),
        (8, 1i128 << 63),
    ] {
        assert!(matches!(m.consts[i].value,ConstVal::Int(n) if n==v));
    }
    assert!(matches!(m.consts[5].value, ConstVal::Byte(65)));
    assert!(matches!(&m.consts[6].value,ConstVal::RomBytes(bytes) if bytes==b"ab"));
}

// @ref LLP 0041.001#trial-rules — binary64 first and direct binary32
// conversions disagree for a decimal just beyond this midpoint.
#[test]
fn float_constants_check_the_actual_token_and_preserve_bits() {
    assert_ne!(
        "1.0000000596046448".parse::<f32>().unwrap(),
        1.0000000596046448_f64 as f32
    );
    for init in [
        "f32 = 1.0000000596046448",
        "f32 = -1.000_000_059_604_644_8",
        "f32 = 3.40282347e38",
        "f64 = 1.0e999",
        "f64 = 1.0e-999",
        "f32 = 1.0e-99",
        "f32 = 1.0 + 2.0",
        "f32 = f32_from_bits(0)",
    ] {
        reject(&format!("const BAD: {init}\n"), "LSR0114");
    }
    reject("const X: f64 = 1.0\nconst Y: f32 = X\n", "LSR0114");
    let m = elaborate_source(
        "float",
        r#"
const NEG: f32 = -0.0
const POS: f32 = -NEG
const TINY: f32 = 1.401298464324817e-45
const HALF: f32 = 1.000000059604644775390625
const HIGH: f32 = 3.4028234663852886e38
const LOW: f64 = -0.0e-999
const BIG: f64 = 1.7976931348623157e308
"#,
    );
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    for (i, bits) in [0x80000000, 0, 1, 0x3f800000, 0x7f7fffff]
        .into_iter()
        .enumerate()
    {
        assert!(matches!(m.consts[i].value,ConstVal::F32(v) if v==bits));
    }
    assert!(matches!(m.consts[5].value,ConstVal::F64(v) if v==1<<63));
    assert!(matches!(m.consts[6].value,ConstVal::F64(v) if v==f64::MAX.to_bits()));
    for expr in ["x == NEG", "f32_to_bits(NEG) == 0"] {
        let src = format!(
            "const NEG: f32 = -0.0\nfn f(in x: f32) -> f32\n requires: {expr}\n{{ return x }}"
        );
        let m = elaborate_source("contract", &src);
        assert!(
            m.diagnostics
                .iter()
                .any(|d| d.message.contains("unsupported in contracts")),
            "{expr} {:?}",
            m.diagnostics
        );
    }
}

#[test]
fn beam_float_import_checks_alias_width() {
    let mut sources = BTreeMap::from([
        (
            "math".to_string(),
            "pub const CELL: f32 = 5.0\n".to_string(),
        ),
        (
            "app".to_string(),
            "use math.{CELL}\nconst SCALE: f32 = CELL\nfn read() -> f32 { return SCALE }"
                .to_string(),
        ),
    ]);
    let p = elaborate_program(&sources);
    assert!(!p.has_errors(), "{p:?}");
    let app = sources.get_mut("app").unwrap();
    *app = app.replace("SCALE: f32", "SCALE: f64");
    assert!(elaborate_program(&sources).has_errors());
}

// @ref LLP 0041.003#width-mismatch — the same spelling must fail in
// slots with no arithmetic, including unused fields and local storage.
#[test]
fn host_width_is_rejected_without_a_target() {
    for src in [
        "const BIG: usize = 4294967296",
        "fn step(in x: usize) -> usize { return x + 1 }",
        "record R { count: usize }",
        "fn read(in x: Slice[usize]) -> u32 { return 0 }",
        "fn local() -> u32 { let x: usize = 7\n return 0 }",
        "record Items { a: FixedArray[usize, 2] }",
    ] {
        let m = elaborate_source("width", src);
        assert!(
            m.diagnostics
                .iter()
                .any(|d| d.message.contains("portable width")),
            "{src}: {:?}",
            m.diagnostics
        );
    }
}

// @ref LLP 0043.010#one-width-rule — a source substitution must not
// accidentally give a typed local less scrutiny than a named constant.
#[test]
fn decimal_refusals_follow_precision_in_expressions() {
    for (width, literal) in [
        ("f32", "1.0000000596046448"),
        ("f32", "-1.000_000_059_604_644_8"),
        ("f32", "1.00000017881393432"),
        ("f32", "3.40282347e38"),
        ("f32", "1.0e-99"),
        ("f64", "1.0e-999"),
        ("f64", "-1.0e999"),
    ] {
        reject(&format!("const N: {width} = {literal}"), "LSR0114");
        for body in [
            format!("return ({literal})"),
            format!("let x: {width} = {literal}\n return x"),
            format!("return accept({literal})"),
        ] {
            let src = format!(
                "fn accept(in x:{width}) -> {width} {{return x}}\nfn f() -> {width} {{ {body} }}"
            );
            reject(&src, "LSR0105");
            reject(&laser_syntax::format_source(&src).unwrap(), "LSR0105");
        }
    }
    let src = "fn f() -> f32 {return 1.0000000596046448}";
    let m = elaborate_source("choice", src);
    let msg = &m.diagnostics[0].message;
    for (s, expected) in [
        ("1.00000000000000000e0", 0x3f800000),
        ("1.00000011920928955e0", 0x3f800001),
    ] {
        assert!(msg.contains(s), "{msg}");
        let check = elaborate_source("spelling", &format!("const X: f32 = {s}"));
        assert!(matches!(check.consts[0].value, ConstVal::F32(n) if n==expected));
    }
}
