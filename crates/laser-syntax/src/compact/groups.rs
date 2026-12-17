//! @ref LLP 0046.047.000#revision — expand only complete statements.
//! @ref LLP 0046.047.001#final-trial-contract — expose an ordinary while loop.
use super::Result;
use super::expressions::{close, expr, parts};
use super::predicates::variable;

pub(super) fn adjacent(t: &[&str]) -> Result<Vec<String>> {
    let invalid = "expected let [a,b] = data[i..+2] with 2 to 8 names and matching width";
    let end = 1 + close(&t[1..])?;
    let ["=", base, "[", start, "..", "+", count, "]"] = &t[end + 1..] else {
        return Err(invalid.into());
    };
    let names = parts(&t[2..end], ",");
    if !variable(base)
        || (*start != "0" && !variable(start))
        || !(2..=8).contains(&names.len())
        || *count != names.len().to_string()
    {
        return Err(invalid.into());
    }
    let mut lines = vec![];
    for (offset, item) in names.iter().enumerate() {
        let [name] = *item else {
            return Err(invalid.into());
        };
        if !variable(name)
            || *name == "_"
            || name == base
            || name == start
            || names[..offset].contains(item)
        {
            return Err("use distinct binding names other than the base or offset".into());
        }
        let literal = offset.to_string();
        let read = match (*start, offset) {
            ("0", _) => expr(&[base, "[", &literal, "]"])?,
            (_, 0) => expr(&[base, "[", start, "]"])?,
            _ => expr(&[base, "[", start, "+", &literal, "]"])?,
        };
        lines.push(format!("let {name} = {read}"));
    }
    Ok(lines)
}

// Only the whole range slot has this meaning. A call in a range
// endpoint, bound or loop body still needs normal edit checking.
pub(super) fn block_header(t: &[&str]) -> bool {
    matches!(
        t,
        [
            "for",
            _,
            "in",
            "blocks" | "blocks_from_end",
            "(",
            ..,
            ")",
            ":"
        ]
    ) && !t.contains(&"..")
        && close(&t[4..]).is_ok_and(|end| end + 6 == t.len())
}

pub(super) fn offsets(t: &[&str], tag: &str) -> Result<[String; 6]> {
    let invalid = "expected for i in blocks(n,4): with a u32 name or slice length and a positive decimal u32 width";
    let id = t[1];
    let [bound @ .., ",", width] = &t[5..t.len() - 2] else {
        return Err(invalid.into());
    };
    let n = match bound {
        [n] if variable(n) => n.to_string(),
        [s, ".", "len"] if variable(s) => format!("{s} . len"),
        _ => return Err(invalid.into()),
    };
    if !variable(id) || id == "_" || id == bound[0] {
        return Err(invalid.into());
    }
    if !width
        .parse::<u32>()
        .is_ok_and(|v| v > 0 && v.to_string() == *width)
    {
        return Err(invalid.into());
    }
    // @ref LLP 0046.047.001#final-trial-contract — the advance is
    // before user code even if the very first statement continues.
    let forward = t[3] == "blocks";
    let end = format!("{tag}end");
    let cursor = format!("{tag}cursor");
    let initial = if forward { "0" } else { &end };
    let left = if forward {
        format!("{end} - {cursor}")
    } else {
        cursor.clone()
    };
    let bind = format!("let {id} = {cursor}");
    let step = if forward {
        format!("{cursor} = {cursor} + {width}")
    } else {
        format!("{cursor} = {cursor} - {width}")
    };
    let (first, second) = if forward { (bind, step) } else { (step, bind) };
    Ok([
        format!("let {end}: u32 = {n}"),
        format!("var {cursor}: u32 = {initial}"),
        format!("while {left} >= {width} {{"),
        format!("invariant {cursor} <= {end}"),
        first,
        second,
    ])
}
