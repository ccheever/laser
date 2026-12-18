//! @ref LLP 0048.003#revision — lane selection, read dependencies
//! and interpretation share a typed operation. No spelling reaches
//! assembly generation after the operands have been parsed.
use super::Result;
use laser_syntax::compact::ModularLanes;
mod routing;
use super::isa::{Access, Layout, Mode, Op, Reg, VECTOR, Width, register};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Arrangement {
    reg: Reg,
    bits: u32,
    full: bool,
}

fn suffix(bits: u32, full: bool) -> String {
    let letter = match bits {
        8 => 'b',
        16 => 'h',
        32 => 's',
        64 => 'd',
        _ => unreachable!(),
    };
    format!("{}{letter}", (if full { 128 } else { 64 }) / bits)
}

fn operand(s: &str) -> Result<Arrangement> {
    let (v, f) = s
        .strip_prefix('v')
        .and_then(|s| s.split_once('.'))
        .ok_or("expected arranged vector")?;
    let reg = register(&format!("q{v}"))?.0;
    let (bits, full) = match f {
        "8b" => (8, false),
        "16b" => (8, true),
        "4h" => (16, false),
        "8h" => (16, true),
        "2s" => (32, false),
        "4s" => (32, true),
        "1d" => (64, false),
        "2d" => (64, true),
        _ => return Err(format!("invalid vector arrangement {s}")),
    };
    Ok(Arrangement { reg, bits, full })
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Pair {
        unsigned: bool,
        acc: bool,
    },
    Combine {
        unsigned: bool,
        sub: bool,
        wide: bool,
        b: Reg,
    },
    // @ref LLP 0048.005#proposal — these operations use one common
    // arrangement for every operand. A 64-bit result clears the top.
    Perm(routing::Map),
    Table {
        index: Reg,
        count: usize,
        keep: bool,
    },
    Modular(ModularLanes),
    Halve {
        unsigned: bool,
        action: Half,
        b: Reg,
    },
    Narrow {
        round: bool,
        shift: u32,
    },
}
use Kind::*;

#[derive(Clone, Copy, Debug)]
enum Half {
    Add,
    Round,
    Sub,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Lanes {
    d: Reg,
    a: Reg,
    // Width of one narrow lane. The Q bit means full-register
    // pairwise work, high inputs or high output, respectively.
    bits: u32,
    q: bool,
    kind: Kind,
}

fn member(group: &[&str], i: usize) -> Result<Arrangement> {
    let mut text = group[i];
    if i == 0 {
        text = text
            .strip_prefix('{')
            .ok_or("expected { before vector tuple")?
            .trim();
    }
    if i + 1 == group.len() {
        text = text
            .strip_suffix('}')
            .ok_or("expected } after vector tuple")?
            .trim();
    }
    operand(text)
}

// @ref LLP 0049.015.000#revision — only table lookup wraps v31 to v0.
// The index and table are always sampled before writing the destination.
fn table_reg(base: Reg, i: usize) -> Reg {
    VECTOR + (base - VECTOR + i) % 32
}

impl Lanes {
    fn table(keep: bool, args: &[&str]) -> Result<(Op, u32)> {
        let [dst, group @ .., idx] = args else {
            return Err("expected destination, byte table and indices".into());
        };
        let (d, index) = (operand(dst)?, operand(idx)?);
        let count = group.len();
        if !(1..=4).contains(&count) || d.bits != 8 || index.bits != 8 || d.full != index.full {
            return Err("expected matching byte vectors and a table of 1..4 registers".into());
        }
        let a = member(group, 0)?.reg;
        for i in 0..count {
            let v = member(group, i)?;
            if !v.full || v.bits != 8 || v.reg != table_reg(a, i) {
                return Err("expected consecutive .16b table registers".into());
            }
        }
        let lanes = Self {
            d: d.reg,
            a,
            bits: 8,
            q: d.full,
            kind: Table {
                index: index.reg,
                count,
                keep,
            },
        };
        Ok((Op::Lanes(lanes), lanes.word()))
    }

    // @ref LLP 0049.014.000#revision — the private convention still
    // owns the register set, including the gap for v8..v15.
    pub(super) fn modular(op: &str, d: &str, a: &str, b: &str) -> Result<(Op, u32)> {
        let lane = ModularLanes::parse(op, d, a, b)?;
        let (d, [a, b]) = lane.registers();
        let checked = |r| register(&format!("q{r}")).map(|p| p.0);
        checked(b)?;
        let lanes = Self {
            d: checked(d)?,
            a: checked(a)?,
            bits: lane.bits(),
            q: lane.full(),
            kind: Modular(lane),
        };
        Ok((Op::Lanes(lanes), lanes.word()))
    }

    pub(super) fn parse(op: &str, args: &[&str]) -> Result<(Op, u32)> {
        if matches!(op, "tbl" | "tbx") {
            return Self::table(op == "tbx", args);
        }
        let wrong = || format!("invalid vector operands for {op}");
        let [d, a, tail @ ..] = args else {
            return Err(wrong());
        };
        let d = operand(d)?;
        let a = operand(a)?;
        let unsigned = op.starts_with('u');
        let upper = op.ends_with('2');
        let (bits, q, kind) = match (op.strip_suffix('2').unwrap_or(op), tail) {
            ("uaddlp" | "saddlp" | "uadalp" | "sadalp", [])
                if !upper && d.full == a.full && d.bits == 2 * a.bits =>
            {
                (
                    a.bits,
                    a.full,
                    Pair {
                        unsigned,
                        acc: op.ends_with("alp"),
                    },
                )
            }
            (
                "uaddl" | "saddl" | "usubl" | "ssubl" | "uaddw" | "saddw" | "usubw" | "ssubw",
                [b],
            ) => {
                let b = operand(b)?;
                let wide = op.trim_end_matches('2').ends_with('w');
                if d.bits != 2 * b.bits
                    || !d.full
                    || b.full != upper
                    || (a.bits, a.full)
                        != if wide {
                            (d.bits, true)
                        } else {
                            (b.bits, upper)
                        }
                {
                    return Err(wrong());
                }
                (
                    b.bits,
                    upper,
                    Combine {
                        unsigned,
                        wide,
                        sub: op.contains("sub"),
                        b: b.reg,
                    },
                )
            }
            ("perm", rest) if d.bits == a.bits && d.full == a.full => {
                (d.bits, d.full, Perm(routing::Map::parse(d, rest)?))
            }
            ("shadd" | "uhadd" | "srhadd" | "urhadd" | "shsub" | "uhsub", [b]) => {
                let b = operand(b)?;
                if d.bits > 32 || [a, b].iter().any(|v| (v.bits, v.full) != (d.bits, d.full)) {
                    return Err(wrong());
                }
                let action = match op {
                    "shsub" | "uhsub" => Half::Sub,
                    "srhadd" | "urhadd" => Half::Round,
                    _ => Half::Add,
                };
                (
                    d.bits,
                    d.full,
                    Halve {
                        unsigned,
                        action,
                        b: b.reg,
                    },
                )
            }
            ("shrn" | "rshrn", [shift]) if d.full == upper && a.full && a.bits == 2 * d.bits => {
                let shift = shift
                    .strip_prefix('#')
                    .and_then(|v| v.parse::<u32>().ok())
                    .filter(|v| (1..=d.bits).contains(v))
                    .ok_or("expected shift in 1..=narrow lane width")?;
                (
                    d.bits,
                    upper,
                    Narrow {
                        round: op.starts_with('r'),
                        shift,
                    },
                )
            }
            _ => return Err(wrong()),
        };
        let lanes = Self {
            d: d.reg,
            a: a.reg,
            bits,
            q,
            kind,
        };
        Ok((Op::Lanes(lanes), lanes.word()))
    }

    fn word(self) -> u32 {
        let Self {
            d,
            a,
            bits,
            q,
            kind,
        } = self;
        let size = (bits.trailing_zeros() - 3) << 22;
        let code = match kind {
            Pair { unsigned, acc } => {
                0x0e202800 | (unsigned as u32) << 29 | size | (acc as u32) << 14
            }
            Combine {
                unsigned,
                sub,
                wide,
                b,
            } => {
                0x0e200000
                    | (unsigned as u32) << 29
                    | size
                    | ((b - VECTOR) as u32) << 16
                    | (sub as u32) << 13
                    | (wide as u32) << 12
            }
            Table { index, count, keep } => {
                0x0e000000
                    | ((index - VECTOR) as u32) << 16
                    | ((count - 1) as u32) << 13
                    | (keep as u32) << 12
            }
            Modular(lane) => return lane.word(),
            Perm(map) => map.word(),
            Halve {
                unsigned,
                action,
                b,
            } => {
                let operation = match action {
                    Half::Add => 0,
                    Half::Round => 1,
                    Half::Sub => 2,
                };
                0x0e200400
                    | size
                    | (unsigned as u32) << 29
                    | operation << 12
                    | ((b - VECTOR) as u32) << 16
            }
            Narrow { round, shift } => 0x0f008400 | (2 * bits - shift) << 16 | (round as u32) << 11,
        };
        code | (q as u32) << 30 | ((a - VECTOR) as u32) << 5 | (d - VECTOR) as u32
    }

    pub(super) fn effects(self) -> (u64, u64) {
        let old = match self.kind {
            Pair { acc, .. } => acc,
            Narrow { .. } => self.q,
            Table { index, count, keep } => {
                let mut reads = 1 << index;
                for i in 0..count {
                    reads |= 1 << table_reg(self.a, i);
                }
                if keep {
                    reads |= 1 << self.d;
                }
                return (reads, 1 << self.d);
            }
            Modular(lane) => {
                let (d, [a, b]) = lane.registers();
                return ((1 << (VECTOR + a)) | (1 << (VECTOR + b)), 1 << (VECTOR + d));
            }
            Perm(map) => return (1 << self.a | map.extra_read(), 1 << self.d),
            Halve { b, .. } | Combine { b, .. } => return ((1 << self.a) | (1 << b), 1 << self.d),
        };
        (
            (1 << self.a) | if old { 1 << self.d } else { 0 },
            1 << self.d,
        )
    }

    pub(super) fn eval(self, regs: &[u128]) -> (Reg, u128) {
        let Self {
            d,
            a,
            bits: n,
            q,
            kind,
        } = self;
        let lane = |r: Reg, bits: u32, i: u32| (regs[r] >> (bits * i)) & ((1u128 << bits) - 1);
        // Extend the narrow value to the host arithmetic width, then
        // keep exactly the hardware result bits after addition.
        let extend = |r, i, unsigned: bool| {
            let x = lane(r, n, i);
            if unsigned || x & (1 << (n - 1)) == 0 {
                x
            } else {
                x | (!0u128 << n)
            }
        };
        let mut value = 0;
        let width = 2 * n;
        let count = 64 / n;
        match kind {
            Pair { unsigned, acc } => {
                for i in 0..if q { count } else { count / 2 } {
                    let sum =
                        extend(a, 2 * i, unsigned).wrapping_add(extend(a, 2 * i + 1, unsigned));
                    let out = if acc {
                        sum.wrapping_add(lane(d, width, i))
                    } else {
                        sum
                    };
                    value |= (out & ((1 << width) - 1)) << (width * i);
                }
            }
            Combine {
                unsigned,
                wide,
                sub,
                b,
            } => {
                for i in 0..count {
                    let j = if q { i + count } else { i };
                    let left = if wide {
                        lane(a, width, i)
                    } else {
                        extend(a, j, unsigned)
                    };
                    let right = extend(b, j, unsigned);
                    let out = if sub {
                        left.wrapping_sub(right)
                    } else {
                        left.wrapping_add(right)
                    };
                    value |= (out & ((1 << width) - 1)) << (width * i);
                }
            }
            Modular(lane) => {
                let (_, [_, b]) = lane.registers();
                value = lane.eval(regs[a], regs[VECTOR + b]);
            }
            Table { index, count, keep } => {
                for i in 0..if q { 16 } else { 8 } {
                    let k = lane(index, 8, i) as usize;
                    let byte = if k < 16 * count {
                        lane(table_reg(a, k / 16), 8, (k % 16) as u32)
                    } else if keep {
                        lane(d, 8, i)
                    } else {
                        0
                    };
                    value |= byte << (8 * i);
                }
            }
            Perm(map) => value = map.eval(regs, a, n, q),
            Halve {
                unsigned,
                action,
                b,
            } => {
                for i in 0..if q { count * 2 } else { count } {
                    let x = extend(a, i, unsigned) as i128;
                    let y = extend(b, i, unsigned) as i128;
                    // Widen before subtracting even in unsigned mode. For
                    // negative odd differences the low bits come from floor.
                    let sum = match action {
                        Half::Add => x + y,
                        Half::Round => x + y + 1,
                        Half::Sub => x - y,
                    };
                    value |= (((sum >> 1) as u128) & ((1 << n) - 1)) << (i * n);
                }
            }
            Narrow { round, shift } => {
                if q {
                    value = regs[d] & u64::MAX as u128;
                }
                let bias = if round { 1u128 << (shift - 1) } else { 0 };
                for i in 0..count {
                    let out = (lane(a, width, i) + bias) >> shift;
                    value |= (out & ((1 << n) - 1)) << ((if q { 64 } else { 0 }) + i * n);
                }
            }
        }
        (d, value)
    }

    pub(super) fn text(self) -> String {
        let Self {
            d,
            a,
            bits: n,
            q,
            kind,
        } = self;
        let v = |r: Reg, bits, full| format!("v{}.{}", r - VECTOR, suffix(bits, full));
        let sign = |u| if u { "u" } else { "s" };
        let upper = if q { "2" } else { "" };
        match kind {
            Pair { unsigned, acc } => format!(
                "{}{} {}, {}",
                sign(unsigned),
                if acc { "adalp" } else { "addlp" },
                v(d, 2 * n, q),
                v(a, n, q)
            ),
            Combine {
                unsigned,
                sub,
                wide,
                b,
            } => format!(
                "{}{}{}{upper} {}, {}, {}",
                sign(unsigned),
                if sub { "sub" } else { "add" },
                if wide { "w" } else { "l" },
                v(d, 2 * n, true),
                if wide { v(a, 2 * n, true) } else { v(a, n, q) },
                v(b, n, q)
            ),
            Table { index, count, keep } => {
                let op = if keep { "tbx" } else { "tbl" };
                let list = (0..count)
                    .map(|i| v(table_reg(a, i), 8, true))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{op} {}, {{{list}}}, {}", v(d, 8, q), v(index, 8, q))
            }
            Modular(lane) => lane.text(),
            Perm(map) => map.text(d, a, n, q),
            Halve {
                unsigned,
                action,
                b,
            } => {
                let name = match action {
                    Half::Add => "hadd",
                    Half::Round => "rhadd",
                    Half::Sub => "hsub",
                };
                format!(
                    "{}{name} {}, {}, {}",
                    sign(unsigned),
                    v(d, n, q),
                    v(a, n, q),
                    v(b, n, q)
                )
            }
            Narrow { round, shift } => format!(
                "{}shrn{upper} {}, {}, #{shift}",
                if round { "r" } else { "" },
                v(d, n, q),
                v(a, 2 * n, true)
            ),
        }
    }

    // Describe the source operation independently of word formation.
    pub(super) fn claim(self) -> String {
        let Self {
            d,
            a,
            bits: n,
            q,
            kind,
        } = self;
        let (d, a) = (d - VECTOR, a - VECTOR);
        match kind {
            Pair { unsigned, acc } => format!(".pair {d} {a} {n} {q} {unsigned} {acc}"),
            Combine {
                unsigned,
                sub,
                wide,
                b,
            } => format!(
                ".combine {d} {a} {} {n} {q} {unsigned} {sub} {wide}",
                b - VECTOR
            ),
            Modular(lane) => {
                let (_, [_, b]) = lane.registers();
                format!(".modular {d} {a} {b} {n} {q} {}", lane.subtract())
            }
            Table { index, count, keep } => {
                format!(".table {d} {a} {} {count} {q} {keep}", index - VECTOR)
            }
            Perm(map) => map.claim(d, a, n, q),
            Halve {
                unsigned,
                action,
                b,
            } => {
                let tag = match action {
                    Half::Add => "add",
                    Half::Round => "rounded",
                    Half::Sub => "sub",
                };
                format!(".halve {d} {a} {} {n} {q} {unsigned} .{tag}", b - VECTOR)
            }
            Narrow { round, shift } => format!(".narrow {d} {a} {n} {q} {round} {shift}"),
        }
    }
}

// @ref LLP 0048.006#revision — LD1/ST1 count vectors. LD2 through
// LD4 and their stores count interleaved fields as well as vectors.
pub(super) fn structure(load: bool, fields: usize, args: &[&str]) -> Result<(Op, u32)> {
    let last = args
        .iter()
        .position(|s| s.ends_with('}'))
        .ok_or("expected vector list in braces")?;
    let count = last + 1;
    let opcode = match (fields, count) {
        (1, 1) => 7,
        (1, 2) => 10,
        (1, 3) => 6,
        (1, 4) => 2,
        (2, 2) => 8,
        (3, 3) => 4,
        (4, 4) => 0,
        _ => return Err("vector count does not match structure instruction".into()),
    };
    let arranged = |i| member(&args[..count], i);
    let a = arranged(0)?;
    if fields > 1 && a.bits == 64 && !a.full {
        return Err("interleaved fields require at least two lanes per register".into());
    }
    for i in 1..count {
        let v = arranged(i)?;
        if v.reg != a.reg + i || v.bits != a.bits || v.full != a.full {
            return Err("expected consecutive vectors with the same structure arrangement".into());
        }
    }
    let [addr, rest @ ..] = &args[count..] else {
        return Err("missing structure address".into());
    };
    let (base, Width::X) = register(
        addr.strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or("expected [xN]")?,
    )?
    else {
        return Err("expected X address".into());
    };
    let bytes = if a.full { 16 } else { 8 };
    let size = bytes * count;
    let (mode, delta, post) = match rest {
        [] => (Mode::Offset, 0, 0),
        [v] if **v == format!("#{size}") => (Mode::Post, size as i32, 0x009f0000),
        _ => {
            return Err(format!(
                "structure increment must equal transfer size #{size}"
            ));
        }
    };
    let code = 0x0c000000
        | (a.full as u32) << 30
        | (load as u32) << 22
        | post
        | opcode << 12
        | (a.bits.trailing_zeros() - 3) << 10
        | (base as u32) << 5
        | (a.reg - VECTOR) as u32;
    Ok((
        Op::Memory(Access {
            load,
            base,
            a: a.reg,
            bytes,
            delta,
            mode,
            layout: Layout::Tuple {
                count,
                fields,
                lane: (a.bits / 8) as usize,
            },
        }),
        code,
    ))
}

impl Access {
    pub(super) fn structure_text(self, fields: usize, lane: usize) -> String {
        let side = if self.load { "ld" } else { "st" };
        let f = suffix(8 * lane as u32, self.bytes == 16);
        let regs = self
            .registers()
            .map(|r| format!("v{}.{f}", r - VECTOR))
            .collect::<Vec<_>>()
            .join(", ");
        let post = if self.updates() {
            format!(", #{}", self.size())
        } else {
            String::new()
        };
        format!("{side}{fields} {{{regs}}}, [x{}]{post}", self.base)
    }

    pub(super) fn vector_claim(self) -> Option<String> {
        if self.a < VECTOR {
            return None;
        }
        let (d, x, bytes, load) = (self.a - VECTOR, self.base, self.bytes, self.load);
        if let Layout::Tuple {
            count,
            fields,
            lane,
        } = self.layout
        {
            Some(format!(
                ".tuple {d} {x} {bytes} {lane} {count} {fields} {load} {}",
                self.updates()
            ))
        } else {
            let mode = match self.mode {
                Mode::Offset => 2,
                Mode::Post => 1,
                Mode::Pre => 3,
            };
            if let Some(b) = self.pair() {
                return Some(format!(
                    ".pairQ {d} {} {x} {load} {mode} ({})",
                    b - VECTOR,
                    self.delta
                ));
            }
            Some(format!(
                ".single {d} {x} {bytes} {load} {mode} ({})",
                self.delta
            ))
        }
    }
}
