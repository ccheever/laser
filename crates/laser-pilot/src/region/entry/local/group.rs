//! @ref LLP 0049.017.013.006#an-authored-group
use super::super::{Body, Iteration, Result, quad};

pub(super) fn headers(body: &mut Body<'_>, groups: &[&str]) -> Result<Option<usize>> {
    if groups.is_empty() {
        if body.iterations.len() != 1 {
            return Err("local calls need one iteration header".into());
        }
        return Ok(None);
    }
    if !body.iterations.is_empty() || groups.len() != 2 {
        return Err("expected full group then scalar group without iterate".into());
    }
    let mut size = 0;
    for (j, line) in groups.iter().enumerate() {
        let words = line.split_whitespace().collect::<Vec<_>>();
        let [label, width, "remaining", rest @ ..] = words.as_slice() else {
            return Err("expected group LABEL WIDTH remaining wN [carry ...]".into());
        };
        let k = width.parse::<usize>().map_err(|_| "invalid group width")?;
        if k.to_string() != *width
            || (if j == 0 {
                !(2..=16).contains(&k)
            } else {
                k != 1
            })
        {
            return Err("full group width must be 2–16 and tail width 1".into());
        }
        let text = format!("iterate {label} index cursor remaining {}", rest.join(" "));
        let cut = Iteration::cursor(&text, &body.labels)?;
        if cut.interval.is_some() || cut.keep.iter().any(|(_, b, _)| *b == Some(cut.index)) {
            return Err("cursor groups have no physical index or interval".into());
        }
        if j == 0 {
            size = k;
        }
        body.iterations.push(cut);
    }
    Ok(Some(size))
}

fn bytes(s: &str) -> Result<usize> {
    quad::vector(s.strip_suffix(".16b").ok_or("expected vN.16b")?)
}

pub(super) fn vector(row: &str) -> Result<Option<(u32, String)>> {
    if let Some((op, rest)) = row.split_once(char::is_whitespace)
        && matches!(op, "bif" | "ext")
    {
        let regs = rest.split(',').map(str::trim).collect::<Vec<_>>();
        let [dest, a, b, tail @ ..] = regs.as_slice() else {
            return Err("expected three byte vectors".into());
        };
        let (d, a, b) = (bytes(dest)?, bytes(a)?, bytes(b)?);
        let fields = (d | (a << 5) | (b << 16)) as u32;
        return Ok(Some(match (op, tail) {
            ("bif", []) => (0x6ee01c00 | fields, format!(".bif {d} {a} {b}")),
            ("ext", [off]) => {
                let j = ["#0", "#4", "#8", "#12"]
                    .iter()
                    .position(|s| s == off)
                    .ok_or("EXT requires a whole-word byte offset")?;
                (
                    0x6e000000 | fields | ((j as u32) << 13),
                    format!(".ext {d} {a} {b} {j}"),
                )
            }
            _ => return Err("expected bif vD,vA,vB or ext vD,vA,vB,#bytes".into()),
        }));
    }
    Ok(quad::parse(row)?.map(|op| (op.word, format!(".plain (.arm ({}))", op.operands))))
}
