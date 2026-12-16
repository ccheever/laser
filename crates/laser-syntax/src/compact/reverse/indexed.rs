//! @ref LLP 0046.043#revision — these are instruction encodings only.
//! The independent decoders check all operand ties and branch targets.
use super::{Result, reg};

pub(super) fn encode(s: &str, distance: u32) -> Result<Option<u32>> {
    let Some((op, args)) = s.split_once(' ') else {
        return Ok(None);
    };
    let fields = args.split(',').map(str::trim).collect::<Vec<_>>();
    let g = |p: &str, prefix: &str| -> Result<u32> {
        let i = p
            .strip_prefix(prefix)
            .and_then(|r| r.parse::<u32>().ok())
            .ok_or("expected indexed register")?;
        if i > 15 || p != format!("{prefix}{i}") {
            return Err("invalid indexed register".into());
        }
        Ok(i)
    };
    let w = |s| g(s, "w");
    let x = |s: &str| g(s, "x");
    let addr = |s: &str| x(s.strip_prefix('[').ok_or("expected address")?);
    Ok(Some(match (op, fields.as_slice()) {
        ("ldp", [a, b, c, "#-16]!"]) => 0x29fe0000 | w(a)? | w(b)? << 10 | addr(c)? << 5,
        ("cmn", [a, "#1"]) => 0x3100041f | w(a)? << 5,
        ("b.eq", ["common"]) => 0x54000000 | distance << 5,
        ("lsr", [d, a, "#2"]) => 0x53027c00 | w(d)? | w(a)? << 5,
        ("cmp", [a, b]) => 0x6b00001f | w(a)? << 5 | w(b)? << 16,
        ("b.hs", ["common"]) => 0x54000002 | distance << 5,
        ("add", [d, a, b, "lsl #5"]) => 0x8b001400 | x(d)? | x(a)? << 5 | x(b)? << 16,
        ("ldp", [a, b, c]) => {
            0xad400000
                | reg(a, "q", "")?
                | reg(b, "q", "")? << 10
                | addr(c.strip_suffix(']').ok_or("unclosed indexed address")?)? << 5
        }
        _ => return Ok(None),
    }))
}
