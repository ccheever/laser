//! @ref LLP 0049.019.007#revised-experiment — parse operands and
//! symbolic call sites only. No addresses, word encoding or selection.
pub mod graph;

use super::{Body, Plan, Result, clobbers, names};

pub struct Caller<'a> {
    pub name: &'a str,
    pub align: u32,
    pub ops: Vec<Op>,
}

#[derive(Clone, Copy, Debug)]
pub enum Op {
    Push(u32),
    Frame,
    Pop(u32),
    Spill(bool, u32, u32, u32),
    Move(u32, u32),
    Shift(u32, u32, u32),
    Offset(u32, u32, u32),
    Load(u32, u32, u32),
    // Index into the ordered list of linked definitions.
    Branch(bool, usize),
}

fn number(s: &str, prefix: &str, max: u32, multiple: u32) -> Result<u32> {
    let n = s
        .strip_prefix(prefix)
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|&n| n <= max && n % multiple == 0 && format!("{prefix}{n}") == s);
    n.ok_or_else(|| format!("invalid caller operand {s}"))
}

fn bracket(s: &str, suffix: &str) -> Result<u32> {
    number(
        s.strip_suffix(suffix).ok_or("expected stack address")?,
        "#",
        252,
        4,
    )
}

fn parse(text: &str, entries: &[&Plan]) -> Result<Op> {
    let (op, args) = text
        .split_once(char::is_whitespace)
        .ok_or("expected caller operands")?;
    let args = args.split(',').map(str::trim).collect::<Vec<_>>();
    let x = |s| number(s, "x", 17, 1);
    let w = |s| number(s, "w", 17, 1);
    Ok(match (op, args.as_slice()) {
        ("stp", ["x29", "x30", "[sp", k]) => Op::Push(number(
            k.strip_suffix("]!").ok_or("expected frame pre-index")?,
            "#-",
            512,
            16,
        )?),
        ("ldp", ["x29", "x30", "[sp]", k]) => Op::Pop(number(k, "#", 496, 16)?),
        ("mov", ["x29", "sp"]) => Op::Frame,
        ("stp" | "ldp", [d, e, "[sp", k]) if op == "stp" || d != e => {
            Op::Spill(op == "ldp", w(d)?, w(e)?, bracket(k, "]")?)
        }
        ("mov", [d, a]) => Op::Move(x(d)?, x(a)?),
        ("lsr", [d, a, k]) => Op::Shift(x(d)?, x(a)?, number(k, "#", 63, 1)?),
        ("add", [d, a, k]) => Op::Offset(x(d)?, x(a)?, number(k, "#", 4095, 1)?),
        ("ldr", [d, a, k]) => Op::Load(
            w(d)?,
            number(a, "[x", 17, 1)?,
            number(
                k.strip_suffix(']').ok_or("expected word address")?,
                "#",
                16380,
                4,
            )?,
        ),
        ("bl" | "b", [label]) => Op::Branch(
            op == "bl",
            entries
                .iter()
                .position(|p| p.name() == *label)
                .ok_or("expected linked destination")?,
        ),
        _ => return Err(format!("unsupported caller instruction {text}")),
    })
}

impl<'a> Caller<'a> {
    pub fn parse(source: &'a str, entries: &[&Plan]) -> Result<Self> {
        let body = Body::parse(source, true)?;
        if body.labels.len() != 1
            || body.rows.len() > 128
            || body.name == "entry"
            || entries
                .iter()
                .any(|p| p.name() == body.name || p.name() == "entry")
        {
            return Err(
                "expected a distinct caller with one entry block of at most 128 words".into(),
            );
        }
        let declared = clobbers(body.declared)?;
        let mut written = 0u128;
        let mut ops = Vec::new();
        for row in &body.rows {
            if !row.calls.is_empty() || row.direct.check(0, 0).is_err() {
                return Err(row.error("caller does not support inline or result contracts"));
            }
            let op = parse(&row.text, entries).map_err(|s| row.error(&s))?;
            if matches!(op, Op::Branch(false, _)) != (ops.len() + 1 == body.rows.len()) {
                return Err(row.error("expected a single tail branch at the end"));
            }
            written |= match op {
                Op::Branch(_, i) => entries[i].clobber,
                Op::Spill(true, d, e, _) => (1 << d) | (1 << e),
                Op::Load(d, ..) | Op::Move(d, _) | Op::Offset(d, ..) | Op::Shift(d, ..) => 1 << d,
                Op::Push(0) | Op::Pop(0) => return Err(row.error("empty caller frame")),
                _ => 0,
            };
            ops.push(op);
        }
        if declared != written {
            return Err(format!(
                "expected caller clobbers {}",
                names(written).join(", ")
            ));
        }
        Ok(Self {
            name: body.name,
            align: body.align,
            ops,
        })
    }
}
