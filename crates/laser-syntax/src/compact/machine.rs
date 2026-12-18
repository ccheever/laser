//! @ref LLP 0046.007#dataflow — the only exposed strings are reconstructed
//! from enumerated forms and range-checked register and lane numbers.
mod bind;
use super::Result;
use bind::Registers;
use std::collections::BTreeSet;

// @ref LLP 0046.031#revision — (0, 0) denotes a scalar input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MachineInput {
    pub unit: u8,
    pub bytes: u8,
}
impl MachineInput {
    pub fn elements(self) -> u8 {
        self.bytes.checked_div(self.unit).unwrap_or(0)
    }
}

// @ref LLP 0046.034#revision — two distinct lanes can share one
// physical register. Neither aliases an integer with the same number.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MachineLocation {
    X(usize),
    Lane(usize, usize),
}
impl MachineLocation {
    // @ref LLP 0049.016.006#revision — check before assigning lane codes.
    // In particular, an invalid X16 would collide with V0.d[0].
    pub fn admissible(self) -> bool {
        match self {
            Self::X(x) => x < 16,
            Self::Lane(v, i) => matches!(v, 0..=7 | 16..=31) && i < 2,
        }
    }

    pub fn proof_code(self) -> usize {
        match self {
            Self::X(r) => r,
            Self::Lane(v, i) => 16 + 2 * v + i,
        }
    }
}
impl std::fmt::Display for MachineLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::X(r) => write!(f, "x{r}"),
            Self::Lane(v, i) => write!(f, "v{v}.d[{i}]"),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResultStores {
    pub base: usize,
    pub count: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MachineLeaf {
    code: Vec<(String, u32)>,
    writes: BTreeSet<String>,
    layout: Vec<MachineInput>,
    reads_flags: bool,
    flags: Option<Producer>,
    pinned: bool,
    widening: bool,
    block: bool,
    inline: bool,
    inputs: Vec<MachineLocation>,
    outputs: Vec<MachineLocation>,
    stores: Option<ResultStores>,
    fields: Vec<String>,
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum Vector {
    Empty,
    Bytes,
    Low,
    Half,
    Single,
    Double,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Producer {
    Sum,
    Difference,
}

struct State<'a> {
    registers: &'a Registers,
    integer: [bool; 16],
    vector: [Vector; 32],
    chunks: [u8; 6],
    leaf: MachineLeaf,
}

fn number(s: &str, limit: usize) -> Result<usize> {
    if let Ok(i) = s.parse::<usize>()
        && i < limit
        && i.to_string() == s
    {
        return Ok(i);
    }
    Err(format!("expected a number in 0..{limit}"))
}

fn immediate(arg: &str, limit: usize) -> Result<usize> {
    number(
        arg.strip_prefix('#')
            .ok_or("expected # and a decimal immediate")?,
        limit,
    )
}

fn reg(arg: &str, class: char, suffix: &str) -> Result<usize> {
    let id = arg
        .strip_prefix(class)
        .and_then(|s| s.strip_suffix(suffix))
        .ok_or_else(|| format!("expected a {class} register with shape {suffix}"))?;
    if matches!(class, 'x' | 'w') {
        return number(id, 16);
    }
    let n = number(id, 32)?;
    if !MachineLocation::Lane(n, 0).admissible() {
        return Err("expected vector register in 0..8 or 16..32".into());
    }
    Ok(n)
}

fn location<'a>(register: &str, ops: &'a [&'a str]) -> Result<(MachineLocation, &'a [&'a str])> {
    if let [".", "d", "[", i, "]", tail @ ..] = ops {
        Ok((
            MachineLocation::Lane(reg(register, 'v', "")?, number(i, 2)?),
            tail,
        ))
    } else {
        Ok((MachineLocation::X(reg(register, 'x', "")?), ops))
    }
}

impl State<'_> {
    fn source(&self, s: &str) -> Result<usize> {
        let r = self.registers.reg(s, 'x', "")?;
        if !self.integer[r] {
            return Err(format!("x{r} is not an initialized integer"));
        }
        Ok(r)
    }
    fn write(&mut self, r: usize) {
        self.integer[r] = true;
        self.leaf.writes.insert(format!("x{r}"));
    }
    fn bytes(&self, src: &str) -> Result<usize> {
        self.full(src, ".16b")
    }

    fn full(&self, src: &str, shape: &str) -> Result<usize> {
        let n = self.registers.reg(src, 'v', shape)?;
        if self.vector[n] != Vector::Bytes {
            return Err("need 16 initialized byte lanes".into());
        }
        Ok(n)
    }

    fn vector(&mut self, r: usize, shape: Vector) {
        self.vector[r] = shape;
        self.leaf.writes.insert(format!("v{r}"));
    }

    // @ref LLP 0046.017#revision — the set determines the footprint,
    // independently of instruction order or destination registers.
    fn address(&mut self, address: &[&str], chunks: u8) -> Result<(usize, u32, String)> {
        // Any X or W write initializes an integer, permanently killing
        // that register's pointer even if the load used a different one.
        let invalid = "load must use the declared view at a live base";
        let (at, chunk, suffix) = match address {
            [at] => (at.strip_suffix(']').ok_or(invalid)?, 0, String::new()),
            [at, offset] if !at.ends_with(']') => {
                let k = match *offset {
                    "#16]" => 1,
                    "#32]" => 2,
                    "#48]" => 3,
                    _ => return Err("expected a byte offset of #16, #32 or #48".into()),
                };
                (*at, k, format!(", #{}", k * 16))
            }
            _ => return Err(invalid.into()),
        };
        let base = self
            .registers
            .reg(at.strip_prefix('[').ok_or(invalid)?, 'x', "")?;
        let index = self
            .leaf
            .inputs
            .iter()
            .position(|&r| r == MachineLocation::X(base))
            .ok_or(invalid)?;
        if self.leaf.layout[index].unit == 0 || self.integer[base] {
            return Err("load needs a live view base for the declared view".into());
        }
        if chunk + u32::from(chunks) > 4 {
            return Err("load exceeds the 64-byte prefix".into());
        }
        let mask = ((1u8 << chunks) - 1) << chunk;
        if self.chunks[index] & mask != 0 {
            return Err("duplicate 16-byte read".into());
        }
        self.chunks[index] |= mask;
        Ok((base, chunk, suffix))
    }

    // @ref LLP 0046.029#revision — the address uses the original base.
    // Both results are written, even if only one contributes to the return.
    fn pair(&mut self, a: &str, b: &str, addr: &[&str]) -> Result<(String, u32)> {
        let vector = a.starts_with('q');
        let class = if vector { 'q' } else { 'x' };
        let d = self.registers.reg(a, class, "")?;
        let e = self.registers.reg(b, class, "")?;
        if d == e {
            return Err("ldp needs two distinct destinations".into());
        }
        let (base, chunk, suffix) = self.address(addr, if vector { 2 } else { 1 })?;
        let (opcode, scaled) = if vector {
            self.vector(d, Vector::Bytes);
            self.vector(e, Vector::Bytes);
            (0xad400000, chunk)
        } else {
            self.write(d);
            self.write(e);
            (0xa9400000, chunk * 2)
        };
        let bits = opcode | scaled << 15 | (e as u32) << 10 | (base as u32) << 5 | d as u32;
        Ok((
            format!("ldp {class}{d}, {class}{e}, [x{base}{suffix}]"),
            bits,
        ))
    }

    // @ref LLP 0046.035#revision — index the final writers by
    // eight-byte field. A store never changes the register file.
    fn store(
        &mut self,
        text: &str,
        slots: &mut [Option<MachineLocation>; 8],
    ) -> Result<(String, u32)> {
        let plan = self.leaf.stores.as_mut().ok_or("unexpected store")?;
        let (op, tail) = text.split_once(' ').ok_or("expected result store")?;
        let parts = tail.split(',').map(str::trim).collect::<Vec<_>>();
        let (sources, address) = match (op, parts.as_slice()) {
            ("str", [a, rest @ ..]) => (vec![*a], rest),
            ("stp", [a, b, rest @ ..]) => (vec![*a, *b], rest),
            _ => return Err("expected only str or stp in result suffix".into()),
        };
        let invalid = "expected result base and optional constant byte offset without writeback";
        let (base, offset) = match address {
            [b] => (b.strip_suffix(']').ok_or(invalid)?, 0),
            [b, k] => (*b, immediate(k.strip_suffix(']').ok_or(invalid)?, 64)?),
            _ => return Err(invalid.into()),
        };
        if self
            .registers
            .reg(base.strip_prefix('[').ok_or(invalid)?, 'x', "")?
            != plan.base
        {
            return Err("wrong result base".into());
        }
        let vector = sources[0].starts_with('q');
        let class = if vector { 'q' } else { 'x' };
        let unit = if vector { 16 } else { 8 };
        if offset % unit != 0 || offset + unit * sources.len() > 64 {
            return Err("result store exceeds or splits a field group".into());
        }
        let (opcode, shift) = match (op, vector) {
            ("str", false) => (0xf9000000, 10),
            ("str", true) => (0x3d800000, 10),
            (_, false) => (0xa9000000, 15),
            (_, true) => (0xad000000, 15),
        };
        let mut bits = opcode | ((offset / unit) as u32) << shift | (plan.base as u32) << 5;
        let mut names = Vec::new();
        for (j, src) in sources.iter().enumerate() {
            let r = self.registers.reg(src, class, "")?;
            names.push(format!("{class}{r}"));
            bits |= (r as u32) << (j * 10);
            for i in 0..unit / 8 {
                let place = if vector {
                    MachineLocation::Lane(r, i)
                } else {
                    MachineLocation::X(r)
                };
                if slots[(offset + j * unit) / 8 + i].replace(place).is_some() {
                    return Err("overlapping result stores".into());
                }
            }
        }
        plan.count += 1;
        let suffix = if offset == 0 {
            String::new()
        } else {
            format!(", #{offset}")
        };
        Ok((
            format!("{op} {}, [x{}{suffix}]", names.join(", "), plan.base),
            bits,
        ))
    }

    fn load(&mut self, dst: &str, address: &[&str]) -> Result<(String, u32)> {
        let (base, chunk, suffix) = self.address(address, 1)?;
        let d = self.registers.reg(dst, 'q', "")?;
        self.vector(d, Vector::Bytes);
        let encoding = 0x3dc00000 | chunk << 10 | (base as u32) << 5 | d as u32;
        Ok((format!("ldr q{d}, [x{base}{suffix}]"), encoding))
    }

    // @ref LLP 0046.009#proposal — every admitted form emits exactly one
    // word. Ordinary assembly uses that spelling. Only the checked
    // selection in LLP 0046.023 emits the modeled encoding directly.
    fn step(&mut self, text: &str) -> Result<(String, u32)> {
        let (op, tail) = text
            .split_once(' ')
            .ok_or("expected instruction operands")?;
        let operands = tail.split(',').map(str::trim).collect::<Vec<_>>();
        let word = |base: u32, d: usize, n: usize, m: usize| {
            base | d as u32 | (n as u32) << 5 | (m as u32) << 16
        };
        match (op, operands.as_slice()) {
            ("rev" | "rbit" | "clz", [d, n]) => {
                let d = self.registers.reg(d, 'x', "")?;
                let n = self.source(n)?;
                self.write(d);
                let (name, base) = match op {
                    "rev" => ("rev", 0xdac00c00),
                    "rbit" => ("rbit", 0xdac00000),
                    _ => ("clz", 0xdac01000),
                };
                Ok((format!("{name} x{d}, x{n}"), word(base, d, n, 0)))
            }
            // @ref LLP 0046.013#proposal — shifts and extraction are aliases
            // of UBFM. In particular LSL #0 is the identity with immr=0.
            ("lsl" | "lsr" | "ror", [d, n, shift]) => {
                let d = self.registers.reg(d, 'x', "")?;
                let n = self.source(n)?;
                let s = immediate(shift, 64)?;
                let (base, r, last) = match op {
                    "lsl" => (0xd3400000, (64 - s) % 64, 63 - s),
                    "lsr" => (0xd3400000, s, 63),
                    _ => (0x93c00000, n, s), // EXTR with both sources equal
                };
                self.write(d);
                Ok((
                    format!("{op} x{d}, x{n}, #{s}"),
                    word(base, d, n, r) | (last as u32) << 10,
                ))
            }
            ("ubfx", [d, n, start, width]) => {
                let d = self.registers.reg(d, 'x', "")?;
                let n = self.source(n)?;
                let start = immediate(start, 64)?;
                let width = immediate(width, 65 - start)?;
                if width == 0 {
                    return Err("expected a positive field width".into());
                }
                let last = (start + width - 1) as u32;
                self.write(d);
                Ok((
                    format!("ubfx x{d}, x{n}, #{start}, #{width}"),
                    word(0xd3400000, d, n, start) | last << 10,
                ))
            }
            // @ref LLP 0049.017.007#revision — sample all inputs before
            // overwriting d, even when the source and destination coincide.
            ("umull" | "umull2" | "umlal" | "umlal2", [dst, a, b]) => {
                self.leaf.widening = true;
                let high = op.ends_with('2');
                let from = if high { ".4s" } else { ".2s" };
                let n = self.full(a, from)?;
                let m = self.full(b, from)?;
                let (d, base) = if op.starts_with("umlal") {
                    (self.full(dst, ".2d")?, 0x2ea08000)
                } else {
                    (self.registers.reg(dst, 'v', ".2d")?, 0x2ea0c000)
                };
                self.vector(d, Vector::Bytes);
                Ok((
                    format!("{op} v{d}.2d, v{n}{from}, v{m}{from}"),
                    word(base | (high as u32) << 30, d, n, m),
                ))
            }
            // @ref LLP 0049.013.000#revision — both operands read the old
            // register file. Only UADALP needs an initialized accumulator.
            ("uaddlp" | "uadalp", [dst, src]) => {
                self.leaf.widening = true;
                let (from, to, size) = if dst.ends_with(".8h") {
                    (".16b", ".8h", 0)
                } else if dst.ends_with(".4s") {
                    (".8h", ".4s", 1)
                } else {
                    (".4s", ".2d", 2)
                };
                let n = self.full(src, from)?;
                let (d, base) = if op == "uadalp" {
                    (self.full(dst, to)?, 0x6e206800)
                } else {
                    (self.registers.reg(dst, 'v', to)?, 0x6e202800)
                };
                self.vector(d, Vector::Bytes);
                Ok((
                    format!("{op} v{d}{to}, v{n}{from}"),
                    word(base | size << 22, d, n, 0),
                ))
            }
            // @ref LLP 0049.014.000#revision — fixed proofs cover full ADD only.
            ("add", [d, a, b]) if d.starts_with('v') => {
                let add = super::ModularLanes::parse(op, d, a, b)?;
                let (d, [a, b]) = add.registers();
                let legal = |r| MachineLocation::Lane(r, 0).admissible();
                if !add.full() || ![d, a, b].into_iter().all(legal) {
                    return Err("expected full vector ADD with v0..v7 or v16..v31".into());
                }
                let add = add.remap(&self.registers.v);
                let (d, [a, b]) = add.registers();
                if ![d, a, b].into_iter().all(legal) {
                    return Err("invalid vector ADD binding".into());
                }
                if self.vector[a] != Vector::Bytes || self.vector[b] != Vector::Bytes {
                    return Err("need 16 initialized byte lanes".into());
                }
                self.leaf.widening |= add.bits() > 8;
                self.vector(d, Vector::Bytes);
                Ok((add.text(), add.word()))
            }
            // @ref LLP 0046.018#proposal — OR reads both full vectors
            // before updating the destination, including tied operands.
            ("orr" | "bic" | "eor", [d, n, m]) if d.starts_with('v') => {
                let d = self.registers.reg(d, 'v', ".16b")?;
                let n = self.bytes(n)?;
                let m = self.bytes(m)?;
                self.vector(d, Vector::Bytes);
                let base = match op {
                    "orr" => 0x4ea01c00,
                    "bic" => 0x4e601c00,
                    // @ref LLP 0046.036#proposal — both operands must be full, even for EOR vN,vN,vN.
                    "eor" => 0x6e201c00,
                    _ => unreachable!(),
                };
                Ok((
                    format!("{op} v{d}.16b, v{n}.16b, v{m}.16b"),
                    word(base, d, n, m),
                ))
            }
            (
                "add" | "sub" | "adds" | "subs" | "mul" | "and" | "bic" | "orr" | "eor",
                [d, n, m],
            ) => {
                let d = self.registers.reg(d, 'x', "")?;
                let n = self.source(n)?;
                let m = self.source(m)?;
                self.write(d);
                if matches!(op, "adds" | "subs") {
                    self.leaf.flags = Some(if op == "adds" {
                        Producer::Sum
                    } else {
                        Producer::Difference
                    });
                }
                let (name, base) = match op {
                    "adds" => ("adds", 0xab000000),
                    "subs" => ("subs", 0xeb000000),
                    "add" => ("add", 0x8b000000),
                    "sub" => ("sub", 0xcb000000),
                    "mul" => ("mul", 0x9b007c00),
                    "and" => ("and", 0x8a000000),
                    "bic" => ("bic", 0x8a200000),
                    "orr" => ("orr", 0xaa000000),
                    _ => ("eor", 0xca000000),
                };
                Ok((format!("{name} x{d}, x{n}, x{m}"), word(base, d, n, m)))
            }
            // @ref LLP 0046.014#proposal — a flag writer defines all NZCV
            // bits and both inputs must exist even if one is never selected.
            ("csel", [d, n, m, cond]) => {
                let d = self.registers.reg(d, 'x', "")?;
                let n = self.source(n)?;
                let m = self.source(m)?;
                if self.leaf.flags.is_none() {
                    return Err("csel needs an earlier adds or subs".into());
                }
                let cc = match *cond {
                    "eq" => 0,
                    "ne" => 1,
                    "hs" => 2,
                    "lo" => 3,
                    "hi" if self.leaf.flags == Some(Producer::Difference) => 8,
                    "ls" if self.leaf.flags == Some(Producer::Difference) => 9,
                    "hi" | "ls" => {
                        return Err("hi and ls require subs as the last flag writer".into());
                    }
                    _ => return Err("expected eq, ne, hs, lo, hi or ls".into()),
                };
                self.leaf.reads_flags = true;
                self.write(d);
                Ok((
                    format!("csel x{d}, x{n}, x{m}, {cond}"),
                    word(0x9a800000, d, n, m) | cc << 12,
                ))
            }
            ("ldr", [dst, address @ ..]) => self.load(dst, address),
            ("ldp", [a, b, address @ ..]) => self.pair(a, b, address),
            // @ref LLP 0046.005#proposal — reduction leaves only lane zero
            // available, even when source and destination share a register.
            ("cnt" | "addv" | "umaxv", [dst, src]) => {
                let n = self.bytes(src)?;
                if op == "cnt" {
                    let d = self.registers.reg(dst, 'v', ".16b")?;
                    self.vector(d, Vector::Bytes);
                    Ok((format!("cnt v{d}.16b, v{n}.16b"), word(0x4e205800, d, n, 0)))
                } else {
                    let d = self.registers.reg(dst, 'b', "")?;
                    self.vector(d, Vector::Low);
                    let base = if op == "addv" { 0x4e31b800 } else { 0x6e30a800 };
                    Ok((format!("{op} b{d}, v{n}.16b"), word(base, d, n, 0)))
                }
            }
            // @ref LLP 0046.027#revision — distinguish both defined bytes
            // from a single low byte or a complete vector.
            ("uaddlv", [dst, src]) if dst.starts_with('s') || dst.starts_with('d') => {
                self.leaf.widening = true;
                let (scalar, from, shape, opcode) = if dst.starts_with('s') {
                    ('s', ".8h", Vector::Single, 0x6e703800)
                } else {
                    ('d', ".4s", Vector::Double, 0x6eb03800)
                };
                let n = self.full(src, from)?;
                let d = self.registers.reg(dst, scalar, "")?;
                self.vector(d, shape);
                Ok((
                    format!("uaddlv {scalar}{d}, v{n}{from}"),
                    word(opcode, d, n, 0),
                ))
            }
            ("uaddlv", [dst, src]) => {
                let n = self.bytes(src)?;
                let d = self.registers.reg(dst, 'h', "")?;
                self.vector(d, Vector::Half);
                Ok((format!("uaddlv h{d}, v{n}.16b"), word(0x6e303800, d, n, 0)))
            }
            // @ref LLP 0049.013.000#revision — after a scalar write only
            // the matching lane-zero extraction is available.
            ("umov", [dst, src]) if src.ends_with(".s[0]") => {
                let d = self.registers.reg(dst, 'w', "")?;
                let n = self.registers.reg(src, 'v', ".s[0]")?;
                if self.vector[n] != Vector::Single {
                    return Err("expected a scalar S reduction".into());
                }
                self.write(d);
                Ok((format!("umov w{d}, v{n}.s[0]"), word(0x0e043c00, d, n, 0)))
            }
            ("umov", [dst, src]) if src.contains(".d[") => {
                let d = self.registers.reg(dst, 'x', "")?;
                let (name, lane) = src
                    .strip_suffix(']')
                    .and_then(|s| s.split_once(".d["))
                    .ok_or("expected vN.d[lane]")?;
                let n = self.registers.reg(name, 'v', "")?;
                let lane = number(lane, 2)?;
                if self.vector[n] != Vector::Bytes
                    && !(lane == 0 && self.vector[n] == Vector::Double)
                {
                    return Err("undefined doubleword lane".into());
                }
                self.write(d);
                Ok((
                    format!("umov x{d}, v{n}.d[{lane}]"),
                    word(0x4e083c00, d, n, lane * 16),
                ))
            }
            ("umov", [dst, src]) if src.ends_with(".h[0]") => {
                let d = self.registers.reg(dst, 'w', "")?;
                let n = self.registers.reg(src, 'v', ".h[0]")?;
                if !matches!(self.vector[n], Vector::Bytes | Vector::Half) {
                    return Err("undefined halfword lane".into());
                }
                self.write(d);
                Ok((format!("umov w{d}, v{n}.h[0]"), word(0x0e023c00, d, n, 0)))
            }
            ("umov", [dst, src]) => {
                let d = self.registers.reg(dst, 'w', "")?;
                let (src, i) = src
                    .strip_suffix(']')
                    .and_then(|s| s.split_once(".b["))
                    .ok_or("expected vN.b[lane]")?;
                let n = self.registers.reg(src, 'v', "")?;
                let lane = number(i, 16)?;
                if matches!(
                    self.vector[n],
                    Vector::Empty | Vector::Single | Vector::Double
                ) || self.vector[n] == Vector::Low && lane != 0
                    || self.vector[n] == Vector::Half && lane > 1
                {
                    return Err("undefined byte lane".into());
                }
                self.write(d);
                Ok((
                    format!("umov w{d}, v{n}.b[{lane}]"),
                    word(0x0e013c00, d, n, lane * 2),
                ))
            }
            _ => Err("unsupported fixed instruction, operands or memory access".into()),
        }
    }
}

impl MachineLeaf {
    pub fn block(&self) -> bool {
        self.block
    }
    pub fn inline_requested(&self) -> bool {
        self.inline
    }
    pub fn input_registers(&self) -> &[MachineLocation] {
        &self.inputs
    }
    pub fn output_registers(&self) -> &[MachineLocation] {
        &self.outputs
    }
    pub fn field_register(&self, index: usize, name: &str) -> Option<MachineLocation> {
        let slot = if self.stores.is_some() {
            index
        } else {
            self.fields.iter().position(|f| f == name)?
        };
        self.outputs.get(slot).copied()
    }
    pub fn stores(&self) -> Option<ResultStores> {
        self.stores
    }
    pub fn code(&self) -> &[(String, u32)] {
        &self.code
    }
    pub fn writes(&self) -> &BTreeSet<String> {
        &self.writes
    }
    pub fn reads_flags(&self) -> bool {
        self.reads_flags
    }
    pub fn writes_flags(&self) -> bool {
        self.flags.is_some()
    }
    pub fn read_bytes(&self) -> u16 {
        self.layout.iter().map(|input| u16::from(input.bytes)).sum()
    }
    pub fn layout(&self) -> &[MachineInput] {
        &self.layout
    }
    /// Select optional proof lemmas. The decoder still reads the raw words.
    pub fn uses_widening(&self) -> bool {
        self.widening
    }
    pub fn pinned(&self) -> bool {
        self.pinned
    }

    pub(super) fn parse(body: &[&str], units: &[u8], block: bool) -> Result<Self> {
        Self::parse_mapped(body, units, block, &Registers::identity())
    }

    fn parse_mapped(
        body: &[&str],
        units: &[u8],
        block: bool,
        registers: &Registers,
    ) -> Result<Self> {
        let inputs = units.len();
        if !(1..=6).contains(&inputs) {
            return Err("expected 1–6 inputs".into());
        }
        let inline = block && body.first() == Some(&"inline");
        let body = &body[usize::from(inline)..];
        let mut fields = Vec::new();
        let mut stores = None;
        let (inputs, outputs, body) = if let ["inputs", rest @ ..] = body {
            if !block {
                return Err("register maps require an Arm64 block".into());
            }
            // @ref LLP 0046.038#revision — consume one location per
            // formal before pairing lanes. A view needs a live X base.
            let mut mapped = Vec::with_capacity(inputs);
            let mut suffix = rest;
            for &unit in units {
                let Some((&name, tail)) = suffix.split_first() else {
                    return Err(format!("expected {inputs} input registers then output xN"));
                };
                let (r, rest) = location(name, tail)
                    .map_err(|e| format!("expected {inputs} input registers: {e}"))?;
                if unit != 0 && !matches!(r, MachineLocation::X(_)) {
                    return Err("view inputs require X registers".into());
                }
                if mapped.contains(&r) {
                    return Err(format!("duplicate input register {r}"));
                }
                mapped.push(r);
                suffix = rest;
            }
            for &r in &mapped {
                if let MachineLocation::Lane(v, i) = r
                    && !mapped.contains(&MachineLocation::Lane(v, 1 - i))
                {
                    return Err(format!("both D lanes of v{v} are required as inputs"));
                }
            }
            match suffix {
                ["output", result, ops @ ..] => {
                    (mapped, vec![MachineLocation::X(reg(result, 'x', "")?)], ops)
                }
                ["stores", name, ops @ ..] => {
                    let base = reg(name, 'x', "")?;
                    if mapped.contains(&MachineLocation::X(base)) {
                        return Err("result base must be distinct from every input".into());
                    }
                    stores = Some(ResultStores { base, count: 0 });
                    (mapped, vec![], ops)
                }
                ["outputs", pairs @ ..] => {
                    let mut rest = pairs;
                    // @ref LLP 0046.020#revision — a field may itself be
                    // called words. Only seek pins after the first quote.
                    let mut results = vec![];
                    while let [field, register, ops @ ..] = rest {
                        if field.starts_with('"') {
                            break;
                        }
                        // @ref LLP 0046.033#revision — the bridge snapshots eight results.
                        if results.len() == 8 {
                            return Err("expected 2–8 named register outputs".into());
                        }
                        if register.starts_with('"') {
                            return Err(format!("missing output register for {field}"));
                        }
                        if !super::expressions::name(field) || fields.iter().any(|f| f == *field) {
                            return Err(format!("invalid or repeated result field {field}"));
                        }
                        let (r, ops) = location(register, ops)?;
                        if results.contains(&r) {
                            return Err(format!("duplicate output register {r}"));
                        }
                        fields.push(field.to_string());
                        results.push(r);
                        rest = ops;
                    }
                    if !(2..=8).contains(&results.len()) {
                        return Err("expected 2–8 named register outputs".into());
                    }
                    (mapped, results, rest)
                }
                _ => {
                    return Err(format!(
                        "expected {inputs} input registers then output xN or outputs"
                    ));
                }
            }
        } else {
            (
                (0..inputs).map(MachineLocation::X).collect(),
                vec![MachineLocation::X(0)],
                body,
            )
        };
        let (ops, pins) = match body.iter().position(|t| *t == "words") {
            Some(i) => (&body[..i], Some(&body[i + 1..])),
            None => (body, None),
        };
        if !(1..=64).contains(&ops.len()) || (!block && ops.last() != Some(&"\"ret\"")) {
            return Err("expected 1–64 fixed instructions ending with a quoted ret".into());
        }
        let inputs = inputs.into_iter().map(|p| registers.location(p)).collect();
        let outputs = outputs.into_iter().map(|p| registers.location(p)).collect();
        if let Some(plan) = &mut stores {
            plan.base = registers.x[plan.base];
        }
        let mut state = State {
            registers,
            integer: [false; 16],
            vector: [Vector::Empty; 32],
            chunks: [0; 6],
            leaf: Self {
                code: vec![],
                writes: BTreeSet::new(),
                layout: units
                    .iter()
                    .map(|&unit| MachineInput { unit, bytes: 0 })
                    .collect(),
                reads_flags: false,
                flags: None,
                pinned: pins.is_some(),
                widening: false,
                block,
                inline,
                inputs,
                outputs,
                stores,
                fields,
            },
        };
        for (&r, &unit) in state.leaf.inputs.iter().zip(units) {
            match r {
                MachineLocation::X(i) => state.integer[i] = unit == 0,
                MachineLocation::Lane(v, _) => state.vector[v] = Vector::Bytes,
            }
        }
        let mut slots = [None; 8];
        for token in &ops[..ops.len() - usize::from(!block)] {
            let raw = token
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or("quote each fixed instruction")?;
            let instruction =
                if state.leaf.stores.is_some_and(|s| {
                    s.count != 0 || raw.starts_with("stp ") || raw.starts_with("str ")
                }) {
                    state.store(raw, &mut slots)?
                } else {
                    state.step(raw)?
                };
            state.leaf.code.push(instruction);
        }
        for (input, mask) in state.leaf.layout.iter_mut().zip(state.chunks) {
            input.bytes = match mask {
                0 if input.unit == 0 => 0,
                1 => 16,
                3 => 32,
                7 => 48,
                15 => 64,
                _ => return Err("machine reads must cover a nonempty prefix without gaps".into()),
            };
        }
        if let Some(plan) = state.leaf.stores {
            if state.integer[plan.base] {
                return Err("result base cannot be overwritten".into());
            }
            let count = slots.iter().flatten().count();
            if count < 2 || slots[..count].contains(&None) {
                return Err(
                    "result stores must cover at least two consecutive words from zero".into(),
                );
            }
            state.leaf.outputs = slots.into_iter().flatten().collect();
        }
        for &place in &state.leaf.outputs {
            let initialized = match place {
                MachineLocation::X(r) => state.integer[r],
                MachineLocation::Lane(v, _) => state.vector[v] == Vector::Bytes,
            };
            if !initialized {
                return Err(format!(
                    "fixed body must initialize {place} and read its declared view"
                ));
            }
        }
        if !block {
            state.leaf.code.push(("ret".into(), 0xd65f03c0));
        }
        if let Some(pins) = pins {
            if pins.len() != ops.len() {
                return Err("pin exactly one word per instruction".into());
            }
            for (i, (pin, (_, word))) in pins.iter().zip(&state.leaf.code).enumerate() {
                let value = pin
                    .strip_prefix("0x")
                    .filter(|s| s.len() == 8 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                    .and_then(|s| u32::from_str_radix(s, 16).ok());
                if value != Some(*word) {
                    return Err(format!("instruction {} requires word 0x{word:08x}", i + 1));
                }
            }
        }
        Ok(state.leaf)
    }
}

// @ref LLP 0049.014.000#revision — sharing the encoding must not
// silently enlarge the fixed proof profile.
#[test]
fn full_add_only() {
    let parse = |s: &str| {
        MachineLeaf::parse(
            &[
                "\"ldr q0, [x0]\"",
                "\"ldr q1, [x1]\"",
                s,
                "\"umov x0, v2.d[0]\"",
            ],
            &[1, 1],
            true,
        )
    };
    for (shape, word) in [
        ("16b", 0x4e218402),
        ("8h", 0x4e618402),
        ("4s", 0x4ea18402),
        ("2d", 0x4ee18402),
    ] {
        let ins = format!("add v2.{shape}, v0.{shape}, v1.{shape}");
        let leaf = parse(&format!("\"{ins}\"")).unwrap();
        assert_eq!(leaf.code()[2], (ins, word));
        assert_eq!(leaf.uses_widening(), shape != "16b");
    }
    for r in [8, 15, 32] {
        for bad in [
            format!("add v{r}.4s, v0.4s, v1.4s"),
            format!("add v2.4s, v{r}.4s, v1.4s"),
            format!("add v2.4s, v0.4s, v{r}.4s"),
        ] {
            assert!(parse(&format!("\"{bad}\"")).is_err(), "{bad}");
        }
    }
    for bad in [
        "sub v2.4s, v0.4s, v1.4s",
        "add v2.8b, v0.8b, v1.8b",
        "add v2.4s, v0.4s, v16.4s",
        "add v2.4s, v2.4s, v0.4s",
    ] {
        assert!(parse(&format!("\"{bad}\"")).is_err(), "{bad}");
    }
}

#[test]
fn widening_products_read_old_operands() {
    let parse = |ins: &str| {
        MachineLeaf::parse(
            &[
                "\"ldr q0, [x0]\"",
                "\"ldr q1, [x1]\"",
                &format!("\"{ins}\""),
                "\"umov x0, v0.d[0]\"",
            ],
            &[4, 4],
            true,
        )
    };
    for (ins, encoding) in [
        ("umull v0.2d, v0.2s, v1.2s", 0x2ea1c000),
        ("umull2 v0.2d, v1.4s, v0.4s", 0x6ea0c020),
        ("umlal v0.2d, v1.2s, v0.2s", 0x2ea08020),
        ("umlal2 v0.2d, v0.4s, v1.4s", 0x6ea18000),
    ] {
        let leaf = parse(ins).unwrap();
        assert_eq!(leaf.code()[2], (ins.to_string(), encoding));
        assert!(leaf.uses_widening());
    }
    for ins in [
        "umlal v2.2d, v0.2s, v1.2s",
        "umlal2 v0.2d, v0.4s, v2.4s",
        "umull v8.2d, v0.2s, v1.2s",
        "umull v0.2d, v0.2s, v1.4s",
        "umull v0.4s, v0.4h, v1.4h",
        "umlal2 v0.2d, v0.2s, v1.2s",
        "smull v0.2d, v0.2s, v1.2s",
        "smlal2 v0.2d, v0.4s, v1.4s",
    ] {
        assert!(parse(ins).is_err(), "{ins}");
    }
}
