//! @ref LLP 0049.019.007#revised-experiment — keep calls out of the
//! leaf proof path. Resolve against the same linked definitions.
use super::inspect::Checked;
use super::{fs, image, io, is_valid_symbol_prefix};
use laser_pilot::region::entry::inspect::link::{Caller, Op};
use std::fmt::Write;

pub(super) fn append(
    out: &mut String,
    path: &str,
    bytes: &[u8],
    prefix: &str,
    main: &Checked<'_>,
    peers: &[Checked<'_>],
) -> Result<(), String> {
    let source = fs::read_to_string(path).map_err(io)?;
    let entries: Vec<_> = std::iter::once(main).chain(peers).collect();
    let plans: Vec<_> = entries.iter().map(|e| &e.plan).collect();
    let caller = Caller::parse(&source, &plans)?;
    let symbol = format!("_{prefix}{}", caller.name);
    if !is_valid_symbol_prefix(&symbol) {
        return Err("invalid caller symbol".into());
    }
    let len = caller.ops.len() * 4;
    let (origin, offset) = image::symbols(bytes)
        .and_then(|s| s.entry(&symbol, len))
        .ok_or_else(|| format!("expected one Darwin Arm64 caller for {symbol}"))?;
    let words: Vec<_> = bytes
        .get(offset..offset + len)
        .ok_or("missing caller words")?
        .chunks_exact(4)
        .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
        .collect();
    let ops = caller
        .ops
        .iter()
        .map(|op| match op {
            Op::Push(n) => format!(".push {n}"),
            Op::Frame => ".frame".into(),
            Op::Pop(n) => format!(".pop {n}"),
            Op::Spill(load, d, e, n) => format!(".spill {load} {d} {e} {n}"),
            Op::Move(d, a) => format!(".move {d} {a}"),
            Op::Shift(d, a, n) => format!(".shift {d} {a} {n}"),
            Op::Offset(d, a, n) => format!(".offset {d} {a} {n}"),
            Op::Load(d, a, n) => format!(".load {d} {a} {n}"),
            Op::Branch(link, i) => format!(".branch {link} {:?}", entries[*i].symbol.as_bytes()),
        })
        .collect::<Vec<_>>()
        .join(", ");
    out.push_str(include_str!("caller.lean"));
    writeln!(
        out,
        "def caller : Caller := ⟨{:?}, {origin}, {offset}, {}, {words:?}, [{ops}]⟩",
        symbol.as_bytes(),
        caller.align
    )
    .unwrap();
    out.push_str("theorem callerWords : caller.checked linkedEntries = true := by decide +kernel\nend Laser.Portable\n");
    Ok(())
}
