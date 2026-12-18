//! @ref LLP 0046.044#contract — decode source to typed operands once.
//! No operand text is ever handed to a native assembler by the compiler.
use super::{Labels, Result};

pub(super) type Reg = usize;
pub(super) const VECTOR: Reg = 16;
pub(super) const N: Reg = 48;
pub(super) const Z: Reg = 49;
pub(super) const C: Reg = 50;
pub(super) const V: Reg = 51;
pub(super) const FLAGS: u64 = 15 << N;

pub(super) fn name(r: Reg) -> String {
    match r {
        0..16 => format!("x{r}"),
        16..48 => format!("v{}", r - VECTOR),
        _ => ["N", "Z", "C", "V"][r - N].into(),
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub(super) enum Width {
    W,
    X,
    Q,
}
use Width::*;

impl Width {
    pub fn bytes(self) -> usize {
        match self {
            W => 4,
            X => 8,
            Q => 16,
        }
    }
    pub fn mask(self) -> u128 {
        u128::MAX >> (128 - 8 * self.bytes())
    }
}

pub(super) fn register(s: &str) -> Result<(Reg, Width)> {
    let (prefix, digits) = s.split_at_checked(1).ok_or("expected register")?;
    let r = digits
        .parse::<usize>()
        .map_err(|_| format!("invalid register {s}"))?;
    if digits != r.to_string() {
        return Err(format!("invalid register {s}"));
    }
    match (prefix, r) {
        ("w", 0..16) => Ok((r, W)),
        ("x", 0..16) => Ok((r, X)),
        ("q", 0..8 | 16..32) => Ok((VECTOR + r, Q)),
        _ => Err(format!(
            "unsupported register {s} in private leaf convention"
        )),
    }
}
fn reg(s: &str, width: Width) -> Result<Reg> {
    let (r, w) = register(s)?;
    if w != width {
        return Err(format!("expected {width:?} register, saw {s}"));
    }
    Ok(r)
}
fn gp(s: &str) -> Result<(Reg, Width)> {
    let p = register(s)?;
    if p.1 == Q {
        return Err("expected W or X register".into());
    }
    Ok(p)
}
fn vec_reg(s: &str) -> Result<Reg> {
    let n = s
        .strip_prefix('v')
        .and_then(|s| s.strip_suffix(".16b"))
        .ok_or("expected vN.16b")?;
    reg(&format!("q{n}"), Q)
}
fn lane(s: &str) -> Result<(Reg, u32)> {
    let (v, n) = s.split_once(".d[").ok_or("expected vN.d[0] or vN.d[1]")?;
    let lane = match n {
        "0]" => 0,
        "1]" => 1,
        _ => return Err("invalid doubleword lane".into()),
    };
    Ok((vec_reg(&format!("{v}.16b"))?, lane))
}
fn imm(s: &str, max: u32) -> Result<u32> {
    s.strip_prefix('#')
        .and_then(|s| s.parse().ok())
        .filter(|v| *v <= max)
        .ok_or_else(|| format!("expected immediate #0..#{max}, saw {s}"))
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Test {
    Always,
    Bit(Reg, bool),
    Zero(Reg, Width, bool),
    BitZero(Reg, u32, bool),
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Logic {
    Or,
    And,
    Xor,
    Bic,
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Mode {
    Offset,
    Pre,
    Post,
}

// @ref LLP 0048.006#revision — an ordinary pair can name unrelated
// registers. Only a structure instruction encodes a consecutive run.
#[derive(Clone, Copy, Debug)]
pub(super) enum Layout {
    Plain(Option<Reg>),
    Tuple {
        count: usize,
        fields: usize,
        lane: usize,
    },
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Access {
    pub load: bool,
    pub base: Reg,
    pub a: Reg,
    pub layout: Layout,
    pub bytes: usize,
    pub delta: i32,
    pub mode: Mode,
}
impl Access {
    pub fn pair(self) -> Option<Reg> {
        match self.layout {
            Layout::Plain(second) => second,
            Layout::Tuple { .. } => None,
        }
    }
    pub fn count(self) -> usize {
        match self.layout {
            Layout::Plain(second) => 1 + usize::from(second.is_some()),
            Layout::Tuple { count, .. } => count,
        }
    }
    pub fn registers(self) -> impl ExactSizeIterator<Item = Reg> {
        (0..self.count()).map(move |i| {
            if i == 0 {
                self.a
            } else {
                self.pair().unwrap_or(self.a + i)
            }
        })
    }
    pub fn size(self) -> usize {
        self.bytes * self.count()
    }
    pub fn updates(self) -> bool {
        !matches!(self.mode, Mode::Offset)
    }
    pub fn offset(self) -> i32 {
        if matches!(self.mode, Mode::Post) {
            0
        } else {
            self.delta
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Op {
    Ret,
    Branch(Test, usize),
    Move(Reg, u32),
    // @ref LLP 0046.044.000#experiment — data movement remains explicit.
    Splat(Reg, u8),
    Extract(Reg, Reg, u32),
    Insert(Reg, Reg, u32),
    Lsl(Reg, Reg, Reg),
    AddImm(Reg, Reg, u32),
    Lsr(Reg, Reg, u32),
    Add(Reg, Reg, Reg, u32),
    Sub(Reg, Reg, u32, bool),
    Cmp(Reg, Reg),
    Cmn(Reg, u32),
    Bits(Logic, Width, Reg, Reg, Reg),
    Lanes(super::lanes::Lanes),
    Memory(Access),
}

// The graph is capped below the smallest branch span. A displacement
// is relative to this instruction, in words, including on a back edge.
pub(super) fn parse(s: &str, pc: usize, labels: &Labels) -> Result<(Op, u32)> {
    use Op::*;
    let (op, rest) = s.split_once(' ').unwrap_or((s, ""));
    let args = rest.split(',').map(str::trim).collect::<Vec<_>>();
    let dest = |label: &str| {
        labels
            .get(label)
            .copied()
            .ok_or_else(|| format!("unknown label {label}"))
    };
    let rel = |to: usize| (to as u32).wrapping_sub(pc as u32);
    let fields = |d: Reg, a: Reg, b: Reg| (d as u32) | ((a as u32) << 5) | ((b as u32) << 16);
    Ok(match (op, args.as_slice()) {
        ("ret", [""]) => (Ret, 0xd65f03c0),
        ("b", [l]) => {
            let to = dest(l)?;
            (Branch(Test::Always, to), 0x14000000 | (rel(to) & 0x3ffffff))
        }
        ("b.eq" | "b.ne" | "b.hs" | "b.lo", [l]) => {
            let (flag, bit, code) = match op {
                "b.eq" => (Z, true, 0),
                "b.ne" => (Z, false, 1),
                "b.hs" => (C, true, 2),
                _ => (C, false, 3),
            };
            let to = dest(l)?;
            (
                Branch(Test::Bit(flag, bit), to),
                0x54000000 | ((rel(to) & 0x7ffff) << 5) | code,
            )
        }
        ("cbz" | "cbnz", [a, l]) => {
            let (r, w) = gp(a)?;
            let to = dest(l)?;
            let code = if w == W { 0x34000000 } else { 0xb4000000 };
            (
                Branch(Test::Zero(r, w, op == "cbz"), to),
                code | ((op == "cbnz") as u32) << 24 | ((rel(to) & 0x7ffff) << 5) | r as u32,
            )
        }
        ("tbz" | "tbnz", [a, k, l]) => {
            let (a, w) = gp(a)?;
            let k = imm(k, if w == W { 31 } else { 63 })?;
            let to = dest(l)?;
            // The current region cap is tighter, but this encoder must
            // remain exact if that cap is raised.
            let distance = to as i128 - pc as i128;
            if !(-8192..8192).contains(&distance) {
                return Err("bit-test branch outside signed 14-bit range".into());
            }
            let code = 0x36000000 | ((op == "tbnz") as u32) << 24 | (k >> 5) << 31 | (k & 31) << 19;
            (
                Branch(Test::BitZero(a, k, op == "tbz"), to),
                code | ((rel(to) & 0x3fff) << 5) | a as u32,
            )
        }
        ("movi", [d, k]) => {
            let d = vec_reg(d)?;
            let k = imm(k, 255)?;
            (
                Splat(d, k as u8),
                0x4f00e400 | ((k & 224) << 11) | ((k & 31) << 5) | (d - VECTOR) as u32,
            )
        }
        ("umov", [d, a]) => {
            let d = reg(d, X)?;
            let (a, n) = lane(a)?;
            (
                Extract(d, a, n),
                0x4e083c00 | n << 20 | fields(d, a - VECTOR, 0),
            )
        }
        ("ins", [d, a]) => {
            let (d, n) = lane(d)?;
            let a = reg(a, X)?;
            (
                Insert(d, a, n),
                0x4e081c00 | n << 20 | fields(d - VECTOR, a, 0),
            )
        }
        ("lsl", [d, a, b]) => {
            let (d, a, b) = (reg(d, X)?, reg(a, X)?, reg(b, X)?);
            (Lsl(d, a, b), 0x9ac02000 | fields(d, a, b))
        }
        ("add" | "sub", [d, a, b]) if d.starts_with('v') => {
            super::lanes::Lanes::modular(op, d, a, b)?
        }
        ("add", [d, a, k]) if k.starts_with('#') => {
            let (d, a, k) = (reg(d, X)?, reg(a, X)?, imm(k, 4095)?);
            (AddImm(d, a, k), 0x91000000 | k << 10 | fields(d, a, 0))
        }
        ("mov", [d, k]) => {
            let d = reg(d, X)?;
            let k = imm(k, 65535)?;
            (Move(d, k), 0xd2800000 | k << 5 | d as u32)
        }
        ("lsr", [d, a, k]) => {
            let (d, a, k) = (reg(d, W)?, reg(a, W)?, imm(k, 31)?);
            (Lsr(d, a, k), 0x53007c00 | k << 16 | fields(d, a, 0))
        }
        ("cmn", [a, k]) => {
            let (a, k) = (reg(a, W)?, imm(k, 4095)?);
            (Cmn(a, k), 0x3100001f | k << 10 | fields(0, a, 0))
        }
        ("cmp", [a, b]) => {
            let (a, b) = (reg(a, W)?, reg(b, W)?);
            (Cmp(a, b), 0x6b00001f | fields(0, a, b))
        }
        ("add", [d, a, b] | [d, a, b, _]) => {
            let k = match args.get(3) {
                None => 0,
                Some(x) => imm(x.strip_prefix("lsl ").ok_or("expected lsl #shift")?, 63)?,
            };
            let (d, a, b) = (reg(d, X)?, reg(a, X)?, reg(b, X)?);
            (Add(d, a, b, k), 0x8b000000 | k << 10 | fields(d, a, b))
        }
        ("sub" | "subs", [d, a, k]) => {
            let (d, a, k) = (reg(d, X)?, reg(a, X)?, imm(k, 4095)?);
            let flags = op == "subs";
            (
                Sub(d, a, k, flags),
                0xd1000000 | (flags as u32) << 29 | k << 10 | fields(d, a, 0),
            )
        }
        ("orr" | "and" | "bic" | "eor", [d, a, b]) => {
            let (kind, vec, scalar) = match op {
                "orr" => (Logic::Or, 0x4ea01c00, 0xaa000000),
                "and" => (Logic::And, 0x4e201c00, 0x8a000000),
                "bic" => (Logic::Bic, 0x4e601c00, 0x8a200000),
                _ => (Logic::Xor, 0x6e201c00, 0xca000000),
            };
            if d.starts_with('v') {
                let (d, a, b) = (vec_reg(d)?, vec_reg(a)?, vec_reg(b)?);
                (
                    Bits(kind, Q, d, a, b),
                    vec | fields(d - VECTOR, a - VECTOR, b - VECTOR),
                )
            } else {
                let (d, a, b) = (reg(d, X)?, reg(a, X)?, reg(b, X)?);
                (Bits(kind, X, d, a, b), scalar | fields(d, a, b))
            }
        }
        ("ld1" | "st1" | "ld2" | "st2" | "ld3" | "st3" | "ld4" | "st4", _) => {
            super::lanes::structure(
                op.starts_with("ld"),
                usize::from(op.as_bytes()[2] - b'0'),
                &args,
            )?
        }
        (
            "uaddlp" | "saddlp" | "uadalp" | "sadalp" | "uaddl" | "uaddl2" | "saddl" | "saddl2"
            | "usubl" | "usubl2" | "ssubl" | "ssubl2" | "uaddw" | "uaddw2" | "saddw" | "saddw2"
            | "usubw" | "usubw2" | "ssubw" | "ssubw2" | "shrn" | "shrn2" | "rshrn" | "rshrn2"
            | "tbl" | "tbx" | "perm" | "shadd" | "uhadd" | "srhadd" | "urhadd" | "shsub" | "uhsub",
            _,
        ) => super::lanes::Lanes::parse(op, &args)?,
        ("ldp" | "stp" | "ldr" | "str" | "ldrb" | "strb", _) => memory(op, &args)?,
        _ => return Err(format!("unsupported Arm64 instruction {s}")),
    })
}

fn memory(op: &str, args: &[&str]) -> Result<(Op, u32)> {
    let load = op.starts_with("ld");
    // D and Q name the same bank. A load to D clears all upper bits.
    let single_d = matches!(op, "ldr" | "str") && args[0].starts_with('d');
    let (a, width) = if single_d {
        register(&format!("q{}", &args[0][1..]))?
    } else {
        register(args[0])?
    };
    let b = if op.ends_with('p') {
        Some(reg(args.get(1).ok_or("missing pair")?, width)?)
    } else {
        None
    };
    let address = args[1 + b.is_some() as usize..].join(",");
    let (base, tail) = address
        .strip_prefix('[')
        .and_then(|s| s.split_once(']'))
        .ok_or("expected [xN] address")?;
    let (base, inside) = base
        .split_once(',')
        .map_or((base, None), |(b, k)| (b, Some(k)));
    let base = reg(base, X)?;
    let (mode, k) = match (inside, tail) {
        // @ref LLP 0046.044#a-bounded-hardware-trial — an offset is
        // measured in bytes and does not change the base register.
        (None, "") => (Mode::Offset, "#0"),
        (Some(k), "") => (Mode::Offset, k),
        (Some(k), "!") => (Mode::Pre, k),
        (None, s) if s.starts_with(',') => (Mode::Post, &s[1..]),
        _ => {
            return Err(
                "expected [base], [base,#offset], [base,#offset]! or [base],#offset".into(),
            );
        }
    };
    let delta = k
        .strip_prefix('#')
        .and_then(|s| s.parse::<i32>().ok())
        .ok_or("invalid byte offset")?;
    let bytes = if single_d {
        8
    } else if op.ends_with('b') && width == W {
        1
    } else {
        width.bytes()
    };
    let m = Access {
        load,
        base,
        a,
        layout: Layout::Plain(b),
        bytes,
        delta,
        mode,
    };
    if (m.updates() && (a == base || b == Some(base))) || (load && b == Some(a)) {
        return Err("overlapping load destinations or writeback base".into());
    }
    let field = |r: Reg| {
        if width == Q {
            (r - VECTOR) as u32
        } else {
            r as u32
        }
    };
    let mut code = field(a) | (base as u32) << 5 | (load as u32) << 22;
    if let Some(b) = b {
        let unit = bytes as i32;
        if delta % unit != 0 || !(-64..64).contains(&(delta / unit)) {
            return Err("invalid scaled pair offset".into());
        }
        code |= match width {
            W => 0x28000000,
            X => 0xa8000000,
            Q => 0xac000000,
        };
        code |= match mode {
            Mode::Offset => 2,
            Mode::Pre => 3,
            Mode::Post => 1,
        } << 23;
        code |= field(b) << 10 | ((delta / unit) as u32 & 127) << 15;
    } else {
        if op.ends_with('b') && width != W {
            return Err("expected byte, W or X access".into());
        }
        code |= match bytes {
            1 => 0x38000000,
            4 => 0xb8000000,
            16 => 0x3c800000,
            8 if single_d => 0xfc000000,
            _ => 0xf8000000,
        };
        if matches!(mode, Mode::Offset) {
            let unit = bytes as i32;
            if delta % unit != 0 || !(0..4096).contains(&(delta / unit)) {
                return Err("invalid scaled single offset".into());
            }
            code |= 0x01000000 | ((delta / unit) as u32) << 10;
        } else {
            if !(-256..256).contains(&delta) {
                return Err("expected signed 9-bit update".into());
            }
            code |= if matches!(mode, Mode::Pre) {
                0xc00
            } else {
                0x400
            };
            code |= (delta as u32 & 511) << 12;
        }
    }
    Ok((Op::Memory(m), code))
}
