//! @ref LLP 0049.017.012.000#selecting-values-across-decisions
//! EQ/NE depend only on Z. Counted LO/HS guards use C. Neither
//! can use an incoming condition or treat SP as a data register.
use super::{Result, Width, register};
pub(super) const NZCV: usize = 64;
pub(super) const FLAGS: u128 = 1 << NZCV;

pub(super) struct Decision {
    pub bits: u32,
    pub operands: String,
    pub reads: u128,
    pub writes: u128,
    pub bound_input: bool,
}

fn data(s: &str) -> Result<usize> {
    let (reg, Width::W) = register(s)? else {
        return Err("decision requires W registers".into());
    };
    Ok(reg)
}

fn source(s: &str) -> Result<(usize, u128)> {
    if s == "wzr" {
        return Ok((31, 0));
    }
    let r = data(s)?;
    Ok((r, 1 << r))
}

pub(super) fn parse(text: &str) -> Result<Option<Decision>> {
    let Some((op, rest)) = text.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    if !matches!(op, "cmp" | "csel") {
        return Ok(None);
    }
    let args = rest.split(',').map(str::trim).collect::<Vec<_>>();
    Ok(Some(match (op, args.as_slice()) {
        ("cmp", [lhs, rhs]) => {
            let a = data(lhs)?;
            let mut reads = 1 << a;
            let (fixed, b) = if let Some(number) = rhs.strip_prefix('#') {
                let k = number
                    .parse::<u32>()
                    .ok()
                    .filter(|&k| k < 4096 && number == k.to_string())
                    .ok_or("cmp immediate must be an unsigned 12-bit literal")?;
                (0x7100001f | (k << 10), k)
            } else {
                let b = data(rhs)?;
                reads |= 1 << b;
                (0x6b00001f | ((b as u32) << 16), b as u32)
            };
            Decision {
                bits: fixed | ((a as u32) << 5),
                operands: format!(".decision (.compare {a} {} {b})", rhs.starts_with('#')),
                reads,
                writes: FLAGS,
                bound_input: rhs.starts_with('#') && b != 0,
            }
        }
        ("csel", [dst, lhs, rhs, cond @ ("eq" | "ne")]) => {
            let d = data(dst)?;
            let (a, x) = source(lhs)?;
            let (b, y) = source(rhs)?;
            let eq = *cond == "eq";
            Decision {
                bits: 0x1a800000
                    | ((b as u32) << 16)
                    | (u32::from(!eq) << 12)
                    | ((a as u32) << 5)
                    | d as u32,
                operands: format!(".decision (.select {d} {a} {b} {eq})"),
                reads: x | y | FLAGS,
                writes: 1 << d,
                bound_input: false,
            }
        }
        _ => return Err("expected cmp wA,wB or #k, or csel wD,wA,wB,eq or ne".into()),
    }))
}

#[derive(Clone, Copy)]
pub(super) enum Action {
    Preserve,
    Compare,
    Threshold,
    Select,
    Guard,
}

#[derive(Clone, Copy)]
pub(super) enum State {
    Missing,
    Fresh,
    Threshold,
    Split,
}

impl State {
    // Each path has its own lifetime. A cached branch outcome is valid
    // for all the consumers of the same definition, including NE uses.
    pub(super) fn enter(self, row: &super::expand::Line, action: Action) -> Result<(Self, usize)> {
        let prior = if row.calls.iter().any(|site| site.entering()) {
            Self::Missing
        } else {
            self
        };
        match action {
            Action::Preserve => Ok((prior, 1)),
            Action::Compare => Ok((Self::Fresh, 1)),
            Action::Threshold => Ok((Self::Threshold, 1)),
            // @ref LLP 0049.017.012.000#several-source-steps-per-visit
            // The guard has two physical edges. Consume this comparison
            // on both. No additional symbolic fork is needed.
            Action::Guard => match prior {
                Self::Threshold => Ok((Self::Missing, 1)),
                _ => {
                    Err(row.error("unsigned guard requires a fresh cmp with a positive immediate"))
                }
            },
            Action::Select => match prior {
                Self::Missing => Err(row.error("csel requires live nzcv on every path")),
                Self::Fresh | Self::Threshold => Ok((Self::Split, 2)),
                Self::Split => Ok((Self::Split, 1)),
            },
        }
    }

    pub(super) fn leave(mut self, row: &super::expand::Line, taken: bool) -> Result<Self> {
        let escape = taken && row.direct.exit.is_some();
        // Expansion visits the innermost call first, including when an
        // exit unwinds several helpers at the same physical instruction.
        for site in &row.calls {
            if site.kills(escape) {
                self = Self::Missing;
            }
            if site.exports(escape) && matches!(self, Self::Missing) {
                return Err(row.error(&site.error("missing exported nzcv")));
            }
        }
        Ok(self)
    }
}
