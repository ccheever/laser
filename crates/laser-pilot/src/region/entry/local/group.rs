//! @ref LLP 0049.017.013.006#an-authored-group
use super::super::{Body, Iteration, Result, quad};
use super::GroupWidth;

pub(super) fn headers(
    body: &mut Body<'_>,
    groups: &[&str],
    span: usize,
) -> Result<Option<Vec<GroupWidth>>> {
    if groups.is_empty() {
        if body.iterations.len() != 1 {
            return Err("local calls need one iteration header".into());
        }
        return Ok(None);
    }
    // @ref LLP 0049.017.013.007#the-programmer-chooses-the-graph
    if !body.iterations.is_empty() {
        return Err("group and iterate cannot be combined".into());
    }
    let mut widths = Vec::new();
    for line in groups {
        let words = line.split_whitespace().collect::<Vec<_>>();
        let [label, width, "remaining", rest @ ..] = words.as_slice() else {
            return Err("expected group LABEL WIDTH remaining wN [carry ...]".into());
        };
        let k = match *width {
            "cases" => GroupWidth::Cases,
            _ => {
                let n = width.parse::<usize>().map_err(|_| "invalid group width")?;
                if n.to_string() != *width || n > 16 {
                    return Err("expected group width 1–16 or 0 for a result store".into());
                }
                if n > span {
                    return Err(format!("group width {n} exceeds span budget {span}"));
                }
                GroupWidth::Fixed(n)
            }
        };
        let text = format!("iterate {label} index cursor remaining {}", rest.join(" "));
        let cut = Iteration::cursor(&text, &body.labels)?;
        if k == GroupWidth::Cases
            && !matches!(cut.interval, Some((lo,hi)) if 1 <= lo && lo <= hi && hi as usize <= span && hi-lo < 16)
        {
            return Err("cases needs 1–16 positive sizes within the span budget".into());
        }
        if k == GroupWidth::Fixed(0) && cut.interval != Some((0, 0)) {
            return Err("terminal group requires in 0..<1".into());
        }
        if cut.keep.iter().any(|(_, b, _)| *b == Some(cut.index)) {
            return Err("cursor groups have no physical index".into());
        }
        widths.push(k);
        body.iterations.push(cut);
    }
    Ok(Some(widths))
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
