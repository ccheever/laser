/// IEEE binary16 to binary32, preserving the sign and all NaN payload bits.
pub fn f16_to_f32(bits: u16) -> f32 {
    let sign = ((bits as u32) & 0x8000) << 16;
    let exp = (bits >> 10) & 31;
    let fraction = (bits & 1023) as u32;
    let word = match exp {
        0 if fraction == 0 => sign,
        0 => {
            let shift = fraction.leading_zeros() - 21;
            sign | ((113 - shift) << 23) | ((fraction << shift) & 1023) << 13
        }
        31 => sign | 0x7f80_0000 | (fraction << 13),
        _ => sign | (((exp as u32) + 112) << 23) | (fraction << 13),
    };
    f32::from_bits(word)
}

fn round_shift_even(value: u32, shift: u32) -> u32 {
    if shift > 31 {
        return 0;
    }
    let quotient = value >> shift;
    let remainder = value & ((1 << shift) - 1);
    let half = 1 << (shift - 1);
    quotient + u32::from(remainder > half || (remainder == half && quotient & 1 != 0))
}

/// IEEE binary32 to binary16, round-to-nearest, ties-to-even; gradual underflow.
/// NaNs retain sign and the top ten payload bits (payload zero becomes one).
pub fn f32_to_f16(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 255) as i32;
    let frac = bits & 0x7f_ffff;
    if exp == 255 {
        return sign
            | 0x7c00
            | if frac == 0 {
                0
            } else {
                ((frac >> 13) as u16).max(1)
            };
    }
    if exp > 142 {
        return sign | 0x7c00;
    }
    if exp < 102 {
        return sign;
    }
    if exp < 113 {
        return sign | round_shift_even(frac | 0x80_0000, (126 - exp) as u32) as u16;
    }
    let rounded = round_shift_even(frac, 13);
    sign | ((((exp - 112) as u32) << 10) + rounded) as u16
}

pub fn bf16_to_f32(bits: u16) -> f32 {
    f32::from_bits((bits as u32) << 16)
}

/// Round-to-nearest, ties-to-even. NaNs keep sign and the top seven payload
/// bits, replacing a truncated zero payload with one (never infinity).
pub fn f32_to_bf16(value: f32) -> u16 {
    let bits = value.to_bits();
    if bits & 0x7f80_0000 == 0x7f80_0000 && bits & 0x007f_ffff != 0 {
        return (bits >> 16) as u16 | u16::from(bits & 0x007f_0000 == 0);
    }
    (bits.wrapping_add(0x7fff + ((bits >> 16) & 1)) >> 16) as u16
}

/// The serialized layout is exactly 18 bytes: little-endian fp16 scale, qs.
/// It is not a Rust ABI struct layout; use `from_bytes` / `to_bytes` for I/O.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Q4Block {
    pub scale: u16,
    pub qs: [u8; 16],
}

impl Q4Block {
    pub fn from_bytes(bytes: [u8; 18]) -> Self {
        let mut qs = [0; 16];
        qs.copy_from_slice(&bytes[2..]);
        Self {
            scale: u16::from_le_bytes([bytes[0], bytes[1]]),
            qs,
        }
    }

    pub fn to_bytes(self) -> [u8; 18] {
        let mut bytes = [0; 18];
        bytes[..2].copy_from_slice(&self.scale.to_le_bytes());
        bytes[2..].copy_from_slice(&self.qs);
        bytes
    }

    // @ref LLP 0010#572-what-laser-offers-on-inference — exact nibble unpacking;
    // the lane brief pins Q4_0's low-half / high-half ordering.
    pub fn dequantize(self) -> [f32; 32] {
        let d = f16_to_f32(self.scale);
        std::array::from_fn(|j| {
            let q = if j < 16 {
                self.qs[j] & 15
            } else {
                self.qs[j - 16] >> 4
            };
            canonical(d * (i32::from(q) - 8) as f32)
        })
    }
}

pub(crate) fn canonical(value: f32) -> f32 {
    if value.is_nan() {
        f32::from_bits(0x7fc0_0000)
    } else {
        value
    }
}

pub(crate) fn maximum(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() {
        return f32::from_bits(0x7fc0_0000);
    }
    if a == 0.0 && b == 0.0 {
        return f32::from_bits(a.to_bits() & b.to_bits());
    }
    if a > b { a } else { b }
}
