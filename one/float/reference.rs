//! What each operation on floats should give, written before Laser S had any (LLP 0068.003). Not what Rust does by itself:
//! `min` gives NaN if one of them is NaN and puts -0 below 0, and `u32(x)` stops for what has no equal u32.
//! A result is the bits, with one NaN for all of them, and a flag that says if it stopped.
#![crate_type = "staticlib"]

#[repr(C)]
pub struct Out {
    bits: u64,
    stops: bool,
}

const NAN: u64 = 0x7ff8_0000_0000_0000;

fn d(x: f64) -> Out {
    Out { bits: if x.is_nan() { NAN } else { x.to_bits() }, stops: false }
}

fn s(x: f32) -> Out {
    Out { bits: if x.is_nan() { 0x7fc0_0000 } else { x.to_bits() as u64 }, stops: false }
}

fn least64(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { f64::NAN } else if a < b || (a == b && a.is_sign_negative()) { a } else { b }
}

fn least32(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() { f32::NAN } else if a < b || (a == b && a.is_sign_negative()) { a } else { b }
}

/// The whole number that is equal to this one, if there is one: from the bits, without a cast of a float.
fn whole(x: f64) -> Option<i128> {
    let b = x.to_bits();
    let (exp, part) = ((b >> 52 & 0x7ff) as i32, (b & ((1 << 52) - 1)) as i128);
    if exp == 0x7ff {
        return None;
    }
    if exp == 0 {
        return if part == 0 { Some(0) } else { None };
    }
    let (m, by) = (part | 1 << 52, exp - 1075);
    let n = if by >= 0 {
        if by > 70 { return None } // larger than any word
        m << by
    } else {
        if by < -52 || m & ((1i128 << -by) - 1) != 0 { return None }
        m >> -by
    };
    Some(if b >> 63 == 1 { -n } else { n })
}

fn word(x: f64, low: i128, high: i128) -> Out {
    match whole(x) {
        Some(n) if n >= low && n <= high => Out { bits: n as u64, stops: false },
        _ => Out { bits: 0, stops: true },
    }
}

/// `a` and `b` are the bits of two floats or words. `op` says what to do.
#[no_mangle]
pub extern "C" fn reference(op: u32, a: u64, b: u64, c: u64) -> Out {
    let (x, y, z) = (f64::from_bits(a), f64::from_bits(b), f64::from_bits(c));
    let (p, q, r) = (f32::from_bits(a as u32), f32::from_bits(b as u32), f32::from_bits(c as u32));
    let yes = |v: bool| Out { bits: v as u64, stops: false };
    match op {
        0 => d(x + y),
        1 => d(x - y),
        2 => d(x * y),
        3 => d(x / y),
        4 => d(x % y),
        5 => d(least64(x, y)),
        6 => d(-least64(-x, -y)),
        7 => d(x.floor()),
        8 => d(x.ceil()),
        9 => d(x.trunc()),
        10 => d(x.round_ties_even()),
        11 => d(x.sqrt()),
        12 => d(f64::from_bits(a & !(1 << 63))),
        13 => d(x.mul_add(y, z)),
        14 => d(f64::from_bits(a ^ 1 << 63)),
        15 => yes(x < y),
        16 => yes(x <= y),
        17 => yes(x == y),
        18 => yes(x != y),
        19 => yes(if x.is_nan() || y.is_nan() { x.is_nan() && y.is_nan() } else { a == b }),
        20 => yes(x.is_nan()),
        21 => yes(a >> 52 & 0x7ff != 0x7ff),
        22 => word(x, 0, u8::MAX as i128),
        23 => word(x, 0, u32::MAX as i128),
        24 => word(x, 0, u64::MAX as i128),
        25 => word(x, i8::MIN as i128, i8::MAX as i128),
        26 => word(x, i32::MIN as i128, i32::MAX as i128),
        27 => word(x, i64::MIN as i128, i64::MAX as i128),
        28 => d(a as u32 as f64),
        29 => if whole(a as f64) == Some(a as i128) { d(a as f64) } else { Out { bits: 0, stops: true } },
        30 => if whole(a as i64 as f64) == Some(a as i64 as i128) { d(a as i64 as f64) } else { Out { bits: 0, stops: true } },
        31 => d(a as f64),
        32 => s(x as f32),
        33 => d(p as f64),
        34 => Out { bits: if x.is_nan() { NAN } else { a }, stops: false },
        35 => s(p + q),
        36 => s(p - q),
        37 => s(p * q),
        38 => s(p / q),
        39 => s(p % q),
        40 => s(least32(p, q)),
        41 => s(-least32(-p, -q)),
        42 => s(p.floor()),
        43 => s(p.round_ties_even()),
        44 => s(p.sqrt()),
        45 => s(p.mul_add(q, r)),
        46 => yes(p < q),
        47 => word(p as f64, 0, u32::MAX as i128),
        48 => word(p as f64, i32::MIN as i128, i32::MAX as i128),
        49 => if whole((a as u32 as f32) as f64) == Some(a as u32 as i128) { s(a as u32 as f32) } else { Out { bits: 0, stops: true } },
        50 => s(a as u32 as f32),
        51 => d(x * y + z),
        52 => s(p * q + r),
        53 | 55 => Out { bits: x as i64 as u64, stops: false },       // NaN is 0, and what is beyond is the last one
        _ => Out { bits: p as i32 as i64 as u64, stops: false },
    }
}

/// For JavaScript: where the answer is.
#[no_mangle]
pub extern "C" fn place(op: u32, a: u64, b: u64, c: u64) -> *const Out {
    static mut LAST: Out = Out { bits: 0, stops: false };
    unsafe { LAST = reference(op, a, b, c); &raw const LAST }
}
