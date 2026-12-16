//! Matched Rust control for caller-owned K rows. Keep the shipping decoder
//! as the independent oracle. This control shares the layout data with K.
use super::k::{Batch, Instruction};

const TABLE: &[u8; 512] = include_bytes!("layout.bin");

// @ref LLP 0046.008#comparison — same column, same validation and quota.
#[cfg_attr(feature = "placement", inline(always))]
#[cfg_attr(not(feature = "placement"), inline(never))]
pub fn boundaries<const WRITE: bool>(code: &[u8], dst: &mut [u32]) -> super::k::Boundary {
    let mut pc = 0;
    let mut count = 0;
    while pc < code.len() {
        let wire = code[pc];
        let i = usize::from(wire) * 2;
        let n = usize::from(u16::from_le_bytes([TABLE[i], TABLE[i + 1]]) & 15);
        let status = if n == 0 {
            2
        } else if n > code.len() - pc {
            3
        } else if WRITE && count == dst.len() {
            4
        } else {
            0
        };
        if status != 0 {
            return super::k::Boundary {
                pc: pc as u32,
                written: if WRITE { count as u32 } else { 0 },
                count: 0,
                status,
                wire,
            };
        }
        if WRITE {
            dst[count] = pc as u32;
        }
        pc += n;
        count += 1;
    }
    super::k::Boundary {
        pc: pc as u32,
        written: if WRITE { count as u32 } else { 0 },
        count: count as u32,
        status: 0,
        wire: 0,
    }
}

#[inline(always)]
pub(super) fn read(code: &[u8], pc: usize) -> Instruction {
    let wire = code[pc];
    let index = usize::from(wire) * 2;
    let n = usize::from(TABLE[index] & 15);
    #[cfg(not(feature = "choices"))]
    let shape = TABLE[index] >> 4;
    let mut r = Instruction {
        pc: pc as u64,
        wire,
        ..Default::default()
    };
    if n == 0 {
        r.status = 2;
        return r;
    }
    let Some(bytes) = code[pc..].get(..n) else {
        r.status = 3;
        return r;
    };
    // @ref LLP 0046.025#decision-test — give optimized Rust the
    // delayed shape computation, retaining the same table and checks.
    #[cfg(feature = "choices")]
    let shape = TABLE[index] >> 4;
    r.width = n as u8;
    r.op = TABLE[index + 1];
    let word = |at| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let half = |at| u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
    if shape >= 10 {
        let (at, delta) = match shape {
            10 | 13 => (n - 1, bytes[n - 1] as i8 as i64),
            11 | 14 => (n - 2, half(n - 2) as i16 as i64),
            12 => (1, word(1) as i32 as i64),
            _ => unreachable!(),
        };
        r.target = r.pc.wrapping_add_signed(delta);
        if at >= 2 {
            r.a = bytes[1];
        }
        if at >= 3 {
            r.b = if shape >= 13 {
                bytes[2] as i8 as u32
            } else {
                bytes[2].into()
            };
        }
        if at >= 4 {
            r.c = bytes[3].into();
        }
        return r;
    }
    if n == 1 {
        return r;
    }
    r.a = bytes[1];
    match shape {
        0 => {
            if n >= 3 {
                r.b = bytes[2].into();
            }
            if n >= 4 {
                r.c = bytes[3].into();
            }
            if n >= 5 {
                r.d = bytes[4].into();
            }
            if n >= 6 {
                r.e = bytes[5].into();
            }
            if n >= 7 {
                r.f = bytes[6];
            }
        }
        1 => r.b = 1,
        2 => r.b = bytes[2] as i8 as u32,
        3 => {
            r.b = bytes[2].into();
            r.c = bytes[3] as i8 as u32;
        }
        4 => r.b = half(2) as i16 as u32,
        5 => {
            r.b = half(2).into();
            if n >= 5 {
                r.c = bytes[4].into();
            }
            if n >= 6 {
                r.d = bytes[5].into();
            }
        }
        6 => {
            r.b = bytes[2].into();
            r.c = half(3).into();
            if n == 6 {
                r.d = bytes[5].into();
            }
        }
        7 => {
            r.b = bytes[2].into();
            r.c = bytes[3].into();
            r.d = half(4).into();
            r.e = bytes[6].into();
        }
        8 => {
            r.b = bytes[2].into();
            r.c = bytes[3].into();
            r.d = bytes[4].into();
            r.e = half(5).into();
            r.f = bytes[7];
        }
        9 => r.b = word(2),
        _ => unreachable!(),
    }
    r
}

#[inline(never)]
fn separate(code: &[u8], pc: usize) -> Instruction {
    read(code, pc)
}

pub fn all(code: &[u8], rows: &mut [Instruction]) -> Batch {
    run::<true>(code, rows)
}

#[inline(never)]
pub fn run<const INLINE: bool>(code: &[u8], rows: &mut [Instruction]) -> Batch {
    let mut count = 0;
    let mut pc = 0;
    while pc < code.len() {
        let r = if INLINE {
            read(code, pc)
        } else {
            separate(code, pc)
        };
        if r.status != 0 || count == rows.len() {
            return Batch {
                pc: pc as u32,
                count: 0,
                wire: r.wire,
                status: if r.status != 0 { r.status } else { 4 },
            };
        }
        rows[count] = r;
        count += 1;
        pc += usize::from(r.width);
    }
    Batch {
        pc: pc as u32,
        count: count as u32,
        ..Default::default()
    }
}
