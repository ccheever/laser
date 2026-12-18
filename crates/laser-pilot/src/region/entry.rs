//! @ref LLP 0049.019.001#evidence — preserve authored operands separately
//! from encoded words. Both must agree with the independent Lean decoder.
use super::isa::{Layout, Logic, Mode, Op, Test, Width};
use super::{Labels, Result, identifier, isa, register};

pub struct Entry {
    pub name: String,
    pub align: u32,
    pub clobber: Vec<usize>,
    pub words: Vec<u32>,
    pub operands: Vec<String>,
    pub stores: Vec<(usize, usize)>,
}

// These are constructors of the closed instruction type in entry/model.lean.
// No source text, names or labels enter the proof or the assembler.
fn operands(op: Op, word: bool) -> Result<String> {
    Ok(match op {
        Op::Ret => ".ret".into(),
        Op::Branch(Test::Always, to) => format!(".jump {to}"),
        Op::Branch(Test::Zero(a, Width::W, zero), to) => format!(".test {a} {zero} {to}"),
        Op::Move(d, k) => format!(".imm {word} {d} {k}"),
        Op::AddImm(d, a, k) => format!(".offset {word} .plus {d} {a} {k}"),
        Op::Sub(d, a, k, false) => format!(".offset {word} .minus {d} {a} {k}"),
        Op::Add(d, a, b, 0) => format!(".binary {word} .plus {d} {a} {b}"),
        Op::Bits(kind, Width::X, d, a, b) => {
            let f = match kind {
                Logic::Or => "bor",
                Logic::And => "band",
                Logic::Xor => "bxor",
                Logic::Bic => return Err("bic outside public entry subset".into()),
            };
            format!(".binary {word} .{f} {d} {a} {b}")
        }
        Op::Memory(m)
            if matches!(m.mode, Mode::Offset)
                && matches!(m.layout, Layout::Plain(None))
                && m.bytes == 4
                && m.delta >= 0
                && m.delta % 4 == 0 =>
        {
            format!(".mem {} {} {} {}", m.load, m.a, m.base, m.delta / 4)
        }
        _ => return Err("instruction outside public entry subset".into()),
    })
}

// @ref LLP 0049.019.002#experiment — the public procedure admits
// both sizes of ordinary data operations. Preserve the closed region
// reader for X operands and reuse its immediate and shift restrictions.
// The sf bit selects the size of exactly these forms.
fn instruction(row: &str, pc: usize, labels: &Labels) -> Result<(Option<Op>, u32, String)> {
    let normalized = row.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let row = normalized.as_str();
    let (name, rest) = row.split_once(' ').unwrap_or((row, ""));
    let mut canonical = String::new();
    let mut word = false;
    if matches!(name, "mov" | "add" | "sub" | "and" | "orr" | "eor") {
        let args = rest.split(',').map(str::trim).collect::<Vec<_>>();
        let (dst, width) = register(args[0])?;
        if width == Width::Q {
            return Err("entry expects W or X operands".into());
        }
        word = width == Width::W;
        let reg = |s: &str| {
            let (r, w) = register(s)?;
            if w != width {
                return Err("expected same-width data registers".to_string());
            }
            Ok(r)
        };
        if let ("mov", [_, src]) = (name, args.as_slice())
            && !src.starts_with('#')
        {
            let src = reg(src)?;
            // ORR with the zero register, no shift. Register 31 cannot
            // be selected by an author, including as an address.
            let bits = if word { 0x2a0003e0 } else { 0xaa0003e0 };
            return Ok((
                None,
                bits | (src as u32) << 16 | dst as u32,
                format!(".copy {word} {dst} {src}"),
            ));
        }
        {
            canonical = format!("{name} x{dst}");
            for arg in args.iter().skip(1) {
                canonical.push(',');
                if arg.starts_with('#') || arg.starts_with("lsl ") {
                    canonical.push_str(arg);
                } else {
                    canonical.push_str(&format!("x{}", reg(arg)?));
                }
            }
        }
    }
    let (op, bits) = isa::parse(
        if canonical.is_empty() {
            row
        } else {
            &canonical
        },
        pc,
        labels,
    )?;
    let authored = operands(op, word)?;
    Ok((
        Some(op),
        if word { bits & 0x7fff_ffff } else { bits },
        authored,
    ))
}

impl Entry {
    pub fn parse(src: &str) -> Result<Self> {
        let mut lines = src.lines().enumerate().filter_map(|(i, s)| {
            let s = s.split_once("//").map_or(s, |(s, _)| s).trim();
            (!s.is_empty()).then_some((i + 1, s))
        });
        let head = lines
            .next()
            .and_then(|(_, s)| s.strip_suffix(':'))
            .unwrap_or("");
        let fields = head.split_whitespace().collect::<Vec<_>>();
        let ["machine", "arm64", name, "abi", "align", n] = fields.as_slice() else {
            return Err("expected machine arm64 NAME abi align BYTES:".into());
        };
        let align = n
            .parse::<u32>()
            .ok()
            .filter(|v| (4..=64).contains(v) && v.is_power_of_two())
            .ok_or("entry alignment must be a power of two from 4 through 64")?;
        if !identifier(name) {
            return Err("invalid machine entry name".into());
        }
        let mut clobber = Vec::new();
        for r in lines
            .next()
            .and_then(|(_, s)| s.strip_prefix("clobber "))
            .ok_or("expected clobber xN, ...")?
            .split(',')
        {
            let (reg, width) = register(r.trim())?;
            if width != Width::X || clobber.contains(&reg) {
                return Err("expected distinct x0..x15 clobbers".into());
            }
            clobber.push(reg);
        }
        let mut labels = Labels::new();
        let mut rows = Vec::new();
        for (line, row) in lines {
            if let Some(label) = row.strip_suffix(':') {
                if !identifier(label) || labels.insert(label.into(), rows.len()).is_some() {
                    return Err(format!("line {line}: invalid or repeated entry label"));
                }
            } else {
                rows.push((line, row));
            }
        }
        let n = rows.len();
        if !(1..=256).contains(&n)
            || labels.get("entry") != Some(&0)
            || labels.values().any(|&p| p == n)
        {
            return Err("expected entry: at start, 1–256 instructions, no trailing labels".into());
        }
        // Forward edges only. At 256 words every displacement fits signed
        // imm19. Bound expansion at joins before replaying both successors.
        let mut visits = vec![0usize; n + 1];
        visits[0] = 1;
        let mut budget = 1024usize;
        let mut words = Vec::new();
        let mut authored = Vec::new();
        let mut stores = Vec::new();
        for (pc, (line, row)) in rows.into_iter().enumerate() {
            let err = |e: String| format!("machine line {line}: {e}");
            let (op, word, operands) = instruction(row, pc, &labels).map_err(err)?;
            if let Some(Op::Memory(m)) = op
                && !m.load
            {
                stores.push((line, m.base));
            }
            authored.push(operands);
            words.push(word);
            let count = visits[pc];
            if count == 0 {
                return Err(err("unreachable instruction".into()));
            }
            budget = budget
                .checked_sub(count)
                .ok_or("entry exceeds 1024 path steps")?;
            if let Some(Op::Branch(_, to)) = op {
                if to <= pc {
                    return Err(err("entry needs a forward branch".into()));
                }
                visits[to] += count;
            }
            if !matches!(op, Some(Op::Ret | Op::Branch(Test::Always, _))) {
                visits[pc + 1] += count;
            }
        }
        if visits[n] != 0 {
            return Err("entry falls through".into());
        }
        Ok(Self {
            name: name.to_string(),
            align,
            clobber,
            words,
            operands: authored,
            stores,
        })
    }
}
