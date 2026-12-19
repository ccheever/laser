//! @ref LLP 0049.017.013.010#predicate-effects
//! Keep operand identity independent of the emitted bits. Only values
//! walkers admit these writers. Cursor movement also needs a group.
use super::super::{Labels, Result, Width, isa, register};

fn word(name: &str) -> Result<usize> {
    let (d, Width::W) = register(name)? else {
        return Err("expected a W register for word arithmetic".into());
    };
    Ok(d)
}

fn source(name: &str) -> Result<usize> {
    if name == "wzr" { Ok(31) } else { word(name) }
}

fn select_increment(op: &str, args: &[&str]) -> Result<(u32, String)> {
    let (dst, left, right, cond) = match (op, args) {
        ("csinc", [d, a, b, c]) => (*d, *a, *b, *c),
        ("cinc", [d, a, c]) => (*d, *a, *a, *c),
        ("cset", [d, c]) => (*d, "wzr", "wzr", *c),
        _ => return Err("expected csinc wD,wA,wB,cond, cinc wD,wA,cond or cset wD,cond".into()),
    };
    let eq = match cond {
        "eq" => true,
        "ne" => false,
        _ => return Err("conditional increment needs eq or ne".into()),
    };
    // CINC and CSET invert the condition on the underlying CSINC.
    let pass = eq == (op == "csinc");
    let (d, a, b) = (word(dst)?, source(left)?, source(right)?);
    let bits = 0x1a800400 | (b as u32) << 16 | u32::from(!pass) << 12 | (a as u32) << 5 | d as u32;
    Ok((bits, format!(".pred (.inc {d} {a} {b} {pass})")))
}

fn arithmetic(op: &str, args: &[&str]) -> Result<(u32, String)> {
    let [dst, left, right] = args else {
        return Err("expected two unshifted arithmetic inputs".into());
    };
    let (d, a) = (word(dst)?, word(left)?);
    let fixed = right.starts_with('#');
    let (name, base) = match (op, fixed) {
        ("adds", true) => ("plus", 0x31000000),
        ("adds", false) => ("plus", 0x2b000000),
        ("subs", true) => ("minus", 0x71000000),
        ("subs", false) => ("minus", 0x6b000000),
        ("ands", false) => ("band", 0x6a000000),
        _ => return Err("expected unshifted W registers for ands".into()),
    };
    let (b, shift) = if let Some(s) = right.strip_prefix('#') {
        let k = s
            .parse::<usize>()
            .ok()
            .filter(|n| *n < 4096 && n.to_string() == s)
            .ok_or("expected unsigned 12-bit immediate")?;
        (k, 10)
    } else {
        (word(right)?, 16)
    };
    let bits = base | (b as u32) << shift | (a as u32) << 5 | d as u32;
    Ok((bits, format!(".pred (.mark .{name} {d} {a} {fixed} {b})")))
}

pub(super) fn predicate(row: &str, pc: usize, labels: &Labels) -> Result<Option<(u32, String)>> {
    let Some((op, rest)) = row.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    Ok(Some(match op {
        "b.eq" | "b.ne" => {
            let (isa::Op::Branch(isa::Test::Bit(isa::Z, eq), dst), bits) =
                isa::parse(&format!("{op} {}", rest.trim()), pc, labels)?
            else {
                return Err("expected a zero flag branch".into());
            };
            (bits, format!(".onZero {eq} {dst}"))
        }
        "adds" | "subs" | "ands" | "csinc" | "cinc" | "cset" => {
            let args = rest.split(',').map(str::trim).collect::<Vec<_>>();
            if op.starts_with('c') {
                select_increment(op, &args)?
            } else {
                arithmetic(op, &args)?
            }
        }
        _ => return Ok(None),
    }))
}

// @ref LLP 0049.017.013.010#memory-effects
pub(super) fn access(row: &str, pc: usize, labels: &Labels) -> Result<Option<(u32, String)>> {
    let Some((op, rest)) = row.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    if !matches!(op, "ldp" | "stp" | "ldr" | "str")
        || !rest.trim().starts_with(['q', 'w'])
        || rest.contains("uxtw")
    {
        return Ok(None);
    }
    let (isa::Op::Memory(m), bits) = isa::parse(&format!("{op} {}", rest.trim()), pc, labels)?
    else {
        return Err("expected immediate W or Q transfer".into());
    };
    // Preserve the ordinary operand forms, especially the output
    // store. The checker uses the same transition for view accesses.
    let q = m.bytes == 16;
    if !m.updates() && ((!q && m.pair().is_none()) || (q && m.delta == 0)) {
        return Ok(None);
    }
    if m.delta % 4 != 0 {
        return Err("cursor offset must be a multiple of four bytes".into());
    }
    let bank = if q { isa::VECTOR } else { 0 };
    let d = m.a - bank;
    let extra = match m.pair() {
        Some(r) => format!("(some {})", r - bank),
        None => "none".into(),
    };
    let mode = match m.mode {
        isa::Mode::Offset => "offset",
        isa::Mode::Post => "post",
        isa::Mode::Pre => "pre",
    };
    Ok(Some((
        bits,
        format!(
            ".access (.mk {} {q} {d} {extra} {} .{mode} ({}))",
            m.load, m.base, m.delta
        ),
    )))
}
