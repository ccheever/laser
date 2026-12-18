//! @ref LLP 0049.019.003#revision — decode the effect of a concrete
//! instruction. A rejected opcode has no default register behaviour.
use super::{Result, V};
#[derive(Debug, Copy, Clone)]
pub(super) struct Mem {
    pub load: bool,
    pub a: usize,
    pub b: Option<usize>,
    pub base: usize,
    pub index: Option<usize>,
    pub writeback: bool,
    pub offset: i32,
    pub bytes: u32,
    pub scale: u32,
    pub uxtw: bool,
}

#[derive(Debug, Copy, Clone)]
pub(super) enum Arg {
    Imm(u32),
    Reg(usize, u32), // LSL
    Extended(usize),
    Other(usize),
}
#[derive(Debug, Copy, Clone)]
pub(super) enum Op {
    Nop,
    Ret,
    Jump(usize),
    Either(usize, Option<usize>, u32),
    Dispatch(usize),
    Adr(usize, i64),
    Mov(usize, u64),
    Copy(usize, usize, bool),
    Arith {
        dst: usize,
        lhs: usize,
        rhs: Arg,
        sub: bool,
        flags: bool,
        wide: bool,
    },
    Ccmp(usize, usize, u32, u32),
    Select(usize, usize, usize, bool, bool),
    Clz(usize, usize),
    And(usize, usize, usize),
    Data(usize, usize, Option<usize>),
    Mem(Mem),
}

fn sign(n: u32, bits: u32) -> i32 {
    ((n << (32 - bits)) as i32) >> (32 - bits)
}

pub(super) fn decode(pc: usize, w: u32) -> Result<Op> {
    use Op::*;
    let d = (w & 31) as usize;
    let a = ((w >> 5) & 31) as usize;
    let b = ((w >> 16) & 31) as usize;
    let slot = ((w >> 10) & 31) as usize;
    let wide = w >> 31 != 0;
    let cond = (w >> 12) & 15;
    let bad = || format!("unsupported entry word 0x{w:08x}");
    let to = |offset: i32| pc.checked_add_signed(offset as isize).ok_or_else(bad);
    if w == 0xd503201f {
        return Ok(Nop);
    }
    if w == 0xd65f03c0 {
        return Ok(Ret);
    }
    if w >> 26 == 5 {
        return Ok(Jump(to(sign(w, 26))?));
    }
    if w & 0xff000010 == 0x54000000 {
        return Ok(Either(to(sign(w >> 5, 19))?, None, w & 15));
    }
    if w & 0x7e000000 == 0x34000000 {
        return Ok(Either(to(sign(w >> 5, 19))?, Some(d), 0));
    }
    if w & 0xfffffc1f == 0xd61f0000 {
        return Ok(Dispatch(a));
    }
    if w & 0x9f000000 == 0x10000000 {
        let delta = sign(((w >> 5) << 2) | ((w >> 29) & 3), 21);
        return Ok(Adr(d, 4 * pc as i64 + i64::from(delta)));
    }
    if w & 0x1f800000 == 0x12800000 {
        if !wide && w & (1 << 22) != 0 {
            return Err(bad());
        }
        let imm = u64::from((w >> 5) & 65535) << (16 * ((w >> 21) & 3));
        let mask = if wide { u64::MAX } else { u32::MAX as u64 };
        return match (w >> 29) & 3 {
            0 => Ok(Mov(d, !imm & mask)),
            2 => Ok(Mov(d, imm & mask)),
            3 => Ok(Data(d, d, None)),
            _ => Err(bad()),
        };
    }
    if !wide && w & (1 << 15) != 0 && (w & 0x1f000000 == 0x0a000000 || w & 0x1f200000 == 0x0b000000)
    {
        return Err(bad());
    }
    if w & 0x7fe0ffe0 == 0x2a0003e0 {
        return Ok(Copy(d, b, wide));
    }
    if w & 0xffe0fc00 == 0x0a000000 {
        return Ok(And(d, a, b));
    }
    if w & 0x1f000000 == 0x0a000000 && w & (3 << 29) != 3 << 29 {
        return Ok(Data(d, a, Some(b)));
    }
    let rhs = match w & 0x1f800000 {
        0x11000000 => Some(Arg::Imm(((w >> 10) & 4095) << (12 * ((w >> 22) & 1)))),
        0x0b000000 | 0x0b800000 if (w >> 21) & 1 == 0 => Some(match (w >> 22) & 3 {
            0 => Arg::Reg(b, (w >> 10) & 63),
            3 => return Err(bad()),
            _ => Arg::Other(b),
        }),
        0x0b000000 if (w >> 22) & 1 == 0 && (w >> 13) & 7 == 2 && (w >> 10) & 7 <= 4 => {
            Some(Arg::Extended(b))
        }
        _ => None,
    };
    if let Some(rhs) = rhs {
        let flags = w & (1 << 29) != 0;
        // Register 31 can mean SP in these forms. Only accept it as
        // a discarded result in a compare, never as a stack address.
        if a == 31 || (d == 31 && !flags) {
            return Err(bad());
        }
        return Ok(Arith {
            dst: d,
            lhs: a,
            rhs,
            sub: w & (1 << 30) != 0,
            flags,
            wide,
        });
    }
    if w & 0xffe00c10 == 0x7a400000 {
        return Ok(Ccmp(a, b, cond, w & 15));
    }
    if w & 0x3fe00800 == 0x1a800000 {
        return Ok(Select(d, a, b, wide, w & 0x40000400 == 0));
    }
    if w & 0xfffffc00 == 0x5ac01000 {
        return Ok(Clz(d, a));
    }
    if matches!(w & 0x7fe0fc00, 0x1ac02000 | 0x1ac02400) {
        return Ok(Data(d, a, Some(b)));
    }

    let load = w & (1 << 22) != 0;
    let mem = |bytes: u32, vector: bool, pair: bool, offset: i32, index, writeback| {
        let start = if vector { V } else { 0 };
        let other = pair.then_some(slot + start);
        if a == 31 || (pair && load && slot == d) || (writeback && !vector && d == a) {
            return Err(bad());
        }
        Ok(Mem(self::Mem {
            load,
            a: d + start,
            b: other,
            base: a,
            index,
            uxtw: index.is_some() && w & (1 << 13) == 0,
            writeback,
            offset,
            scale: if index.is_some() && w & 4096 != 0 {
                bytes
            } else {
                1
            },
            bytes,
        }))
    };
    // @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
    // LDRB Wt,[Xn,Xm]. Only the unshifted X spelling. No UXTW,
    // register 31, signed extension, immediate or post-index forms.
    if w & 0xffe0fc00 == 0x38606800 && d < 18 && a < 18 && b < 18 {
        return mem(1, false, false, 0, Some(b), false);
    }
    for (size, pair, plain, unscaled, vector) in [
        (4, 0x29000000, 0xb9000000, 0xb8000000, false),
        (8, 0xa9000000, 0xf9000000, 0xf8000000, false),
        (16, 0xad000000, 0x3d800000, 0x3c800000, true),
    ] {
        if w & 0xff800000 == pair {
            return mem(
                size,
                vector,
                true,
                sign(w >> 15, 7) * size as i32,
                None,
                false,
            );
        }
        if w & 0xff800000 == plain {
            return mem(
                size,
                vector,
                false,
                ((w >> 10) & 4095) as i32 * size as i32,
                None,
                false,
            );
        }
        if w & 0xffa00c00 == unscaled || w & 0xffa00c00 == unscaled | 0x400 {
            return mem(size, vector, false, sign(w >> 12, 9), None, w & 0x400 != 0);
        }
        if w & 0xffa0cc00 == unscaled | 0x204800 {
            return mem(size, vector, false, 0, Some(b), false);
        }
    }
    // S,D,Q and lane aliases overlap the same vector. Partial writes
    // consume the previous value. A scalar FMOV reads only its source.
    match w & 0xffe0fc00 {
        0x4ea08400 | 0x4ee08400 | 0x4e802800 | 0x4e806800 | 0x4e000000 | 0x6ea03400
        | 0x6ea03c00 => return Ok(Data(V + d, V + a, Some(V + b))),
        _ => (),
    }
    match w & 0xfffffc00 {
        0x6ea02800 | 0x5ef1b800 | 0x4eb1b800 | 0x4e040400 | 0x4e0c0400 | 0x4e140400
        | 0x4e1c0400 => Ok(Data(V + d, V + a, None)),
        0x4e040c00 | 0x4e080c00 => Ok(Data(V + d, a, None)),
        0x4e081c00 | 0x4e181c00 | 0x4e041c00 | 0x4e0c1c00 | 0x4e141c00 | 0x4e1c1c00 => {
            Ok(Data(V + d, V + d, Some(a)))
        }
        0x1e260000 | 0x9e660000 => Ok(Data(d, V + a, None)),
        _ => Err(bad()),
    }
}

#[test]
fn validate_extended_register_fields() {
    assert!(decode(0, 0x0bc20020).is_err());
    for w in [0x52c00000, 0x0a008000, 0x0b008000] {
        assert!(decode(0, w).is_err());
        assert!(decode(0, w | (1 << 31)).is_ok());
    }
    let add = 0x8b244843; // add x3, x2, w4, uxtw #2
    assert!(matches!(
        decode(0, add),
        Ok(Op::Arith {
            rhs: Arg::Extended(4),
            ..
        })
    ));
    assert!(decode(0, add | (1 << 22)).is_err());
    assert!(decode(0, add | (1 << 12)).is_err());
}
