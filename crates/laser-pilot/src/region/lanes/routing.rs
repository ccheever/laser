//! @ref LLP 0048.005#revision — the author supplies a lane selection
//! and an independent code requirement. Only typed forms reach the
//! assembler. Pilot reads the author's table even for destructive uses.
use super::{Arrangement, Reg, Result, VECTOR, operand, suffix};

#[derive(Clone, Copy, Debug)]
enum Form {
    Reverse(u32),
    Separate(bool),
    Transpose(bool),
    Zip(bool),
    Window(u32),
}

impl Form {
    fn spelling(self) -> String {
        let side = |upper| if upper { 2 } else { 1 };
        match self {
            Self::Reverse(width) => format!("rev{width}"),
            Self::Separate(high) => format!("uzp{}", side(high)),
            Self::Transpose(high) => format!("trn{}", side(high)),
            Self::Zip(high) => format!("zip{}", side(high)),
            Self::Window(_) => "ext".into(),
        }
    }

    fn source(self, bits: u32, count: u32, i: u32) -> u32 {
        match self {
            Self::Reverse(width) => i ^ (width / bits - 1),
            Self::Separate(high) => 2 * i + high as u32,
            Self::Transpose(high) => (i & !1) + high as u32 + (i & 1) * count,
            Self::Zip(high) => (i + high as u32 * count) / 2 + (i & 1) * count,
            Self::Window(offset) => i + offset,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Map {
    form: Form,
    base: u32,
    b: Option<Reg>,
    lanes: [u8; 16],
}

impl Map {
    pub(super) fn parse(d: Arrangement, rest: &[&str]) -> Result<Self> {
        let (b, indices, code) = match rest {
            [map, code] => (None, map, code),
            [v, map, code] => {
                let b = operand(v)?;
                if (b.bits, b.full) != (d.bits, d.full) {
                    return Err("permutation arrangement mismatch".into());
                }
                (Some(b.reg), map, code)
            }
            _ => return Err("expected a lane list and exact permutation selector".into()),
        };
        let count = (if d.full { 128 } else { 64 }) / d.bits;
        let mut ids = indices
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .ok_or("expected [lane indices]")?
            .split_ascii_whitespace();
        let mut lanes = [0; 16];
        for index in &mut lanes[..count as usize] {
            *index = ids
                .next()
                .and_then(|s| s.parse::<u8>().ok())
                .ok_or("missing or invalid lane index")?;
        }
        if ids.next().is_some() {
            return Err("too many lane indices".into());
        }
        let width = (d.full as u32) << 30 | (d.bits.trailing_zeros() - 3) << 22;
        let mut choices = vec![];
        if b.is_none() {
            for (bits, word) in [(16, 0x0e201800), (32, 0x2e200800), (64, 0x0e200800)] {
                if d.bits < bits {
                    choices.push((Form::Reverse(bits), width | word));
                }
            }
        } else if count >= 2 {
            for high in [false, true] {
                let w = width | ((high as u32) << 14);
                choices.push((Form::Separate(high), w | 0x0e001800));
                choices.push((Form::Transpose(high), w | 0x0e002800));
                choices.push((Form::Zip(high), w | 0x0e003800));
            }
            if d.bits == 8 {
                for k in 0..count {
                    choices.push((Form::Window(k), width | 0x2e000000 | (k << 11)));
                }
            }
        }
        // @ref LLP 0048.005#assessment — discovery never picks an
        // encoding, even when only one modeled spelling has this map.
        if *code == "#?" {
            let hits = choices
                .iter()
                .filter(|(form, _)| {
                    (0..count).all(|i| lanes[i as usize] as u32 == form.source(d.bits, count, i))
                })
                .map(|(form, base)| format!("#{} or #0x{base:08x}", form.spelling()))
                .collect::<Vec<_>>();
            if hits.is_empty() {
                return Err("no modeled single instruction realizes this lane map".into());
            }
            return Err(format!(
                "choose an exact permutation encoding from {}",
                hits.join(", ")
            ));
        }
        // A mnemonic and the shape identify one exact instruction.
        // EXT also needs its byte offset, fixed by the first map entry.
        // Numeric demands include all register fields, reserved and size bits.
        let (form, base) = if let Some(hex) = code.strip_prefix("#0x") {
            let word = (hex.len() == 8 && hex.bytes().all(|c| c.is_ascii_hexdigit()))
                .then(|| u32::from_str_radix(hex, 16).ok())
                .flatten()
                .ok_or("expected #0x and eight hexadecimal digits")?;
            choices.into_iter().find(|&(_, base)| word == base)
        } else {
            let name = code
                .strip_prefix('#')
                .ok_or("expected #mnemonic, #0x followed by eight digits or #?")?;
            choices.into_iter().find(|(form, _)| {
                form.spelling() == name && !matches!(form, Form::Window(k) if *k != lanes[0] as u32)
            })
        }
        .ok_or("encoding unavailable for this permutation shape, use #? to list matches")?;
        for i in 0..count {
            let want = form.source(d.bits, count, i);
            if lanes[i as usize] as u32 != want {
                return Err(format!(
                    "{} requires lane {i} to read index {want}",
                    form.spelling()
                ));
            }
        }
        Ok(Self {
            form,
            base,
            b,
            lanes,
        })
    }

    pub(super) fn word(self) -> u32 {
        self.base | self.b.map_or(0, |b| ((b - VECTOR) as u32) << 16)
    }
    pub(super) fn extra_read(self) -> u64 {
        self.b.map_or(0, |b| 1 << b)
    }

    pub(super) fn eval(self, regs: &[u128], a: Reg, n: u32, full: bool) -> u128 {
        let count = (if full { 128 } else { 64 }) / n;
        let mut out = 0;
        for i in 0..count {
            let from = self.lanes[i as usize] as u32;
            let src = if from < count { a } else { self.b.unwrap() };
            let data = regs[src] >> ((from % count) * n);
            out |= (data & ((1u128 << n) - 1)) << (i * n);
        }
        out
    }

    pub(super) fn text(self, d: Reg, a: Reg, n: u32, q: bool) -> String {
        let v = |r| format!("v{}.{}", r - VECTOR, suffix(n, q));
        let mut s = format!("{} {}, {}", self.form.spelling(), v(d), v(a));
        if let Some(b) = self.b {
            s.push_str(&format!(", {}", v(b)));
        }
        if let Form::Window(k) = self.form {
            s.push_str(&format!(", #{k}"));
        }
        s
    }

    pub(super) fn claim(self, d: usize, a: usize, n: u32, q: bool) -> String {
        let b = self
            .b
            .map_or("none".into(), |b| format!("(some {})", b - VECTOR));
        let map = &self.lanes[..((if q { 128 } else { 64 }) / n) as usize];
        format!(".route {d} {a} {b} {n} {q} {} {map:?}", self.base)
    }
}
