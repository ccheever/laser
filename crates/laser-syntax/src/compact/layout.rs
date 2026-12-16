//! @ref LLP 0046.000#proposal — carry the requested numbers to the resolved
//! aggregate. Do not duplicate the layout algorithm in the surface parser.
use super::{Line, Result};

fn number(s: &str, line: usize) -> Result<u32> {
    if s.bytes().all(|b| b.is_ascii_digit())
        && let Ok(n) = s.parse()
    {
        return Ok(n);
    }
    Err(format!(
        "K line {line}: expected a decimal layout value fitting u32"
    ))
}

pub(super) fn extract(rows: &mut [Line<'_>]) -> Result<Vec<Option<String>>> {
    let mut attrs = vec![None; rows.len()];
    for i in 0..rows.len() {
        let (head, rest) = rows[i..].split_first_mut().unwrap();
        let t = head.tokens.as_slice();
        let ["record", _, "size", size, "align", align, ":"] =
            t.strip_prefix(&["pub"]).unwrap_or(t)
        else {
            continue;
        };
        if head.depth != 0 {
            return Err(format!(
                "K line {}: layout requires a top-level record",
                head.number
            ));
        }
        let mut values = vec![number(size, head.number)?, number(align, head.number)?];
        head.tokens.drain(t.len() - 5..t.len() - 1);
        for field in rest.iter_mut().take_while(|r| r.depth != 0) {
            let [_, ":", ty @ .., "at", offset] = field.tokens.as_slice() else {
                return Err(format!(
                    "K line {}: every field needs `at OFFSET`",
                    field.number
                ));
            };
            if !matches!(
                ty,
                ["u8" | "u32" | "u64" | "i32" | "i64" | "f32" | "f64" | "bool"]
            ) && super::expressions::fixed_field_bytes(ty).is_none()
            {
                return Err(format!(
                    "K line {}: expected a fixed scalar or private fixed array",
                    field.number
                ));
            }
            values.push(number(offset, field.number)?);
            field.tokens.truncate(field.tokens.len() - 2);
        }
        if values.len() == 2 {
            return Err(format!(
                "K line {}: layout needs at least one field",
                head.number
            ));
        }
        let list = values
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        attrs[i] = Some(format!("@k_layout({list}) "));
    }
    Ok(attrs)
}
