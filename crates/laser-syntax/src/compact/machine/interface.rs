//! @ref LLP 0049.018.001#revision — validate each side of the physical
//! interface separately so a failure belongs to the row that declared it.
use super::super::expressions::name;
use super::{MachineLocation, Result, ResultStores, number, reg};

fn location<'a>(register: &str, ops: &'a [&'a str]) -> Result<(MachineLocation, &'a [&'a str])> {
    if let [".", "d", "[", i, "]", tail @ ..] = ops {
        Ok((
            MachineLocation::Lane(reg(register, 'v', "")?, number(i, 2)?),
            tail,
        ))
    } else {
        Ok((MachineLocation::X(reg(register, 'x', "")?), ops))
    }
}

type Locations<'a> = (Vec<MachineLocation>, &'a [&'a str]);

pub(super) fn inputs<'a>(rest: &'a [&'a str], units: &[u8]) -> Result<Locations<'a>> {
    let inputs = units.len();
    // @ref LLP 0046.038#revision — consume one location per
    // formal before pairing lanes. A view needs a live X base.
    let mut mapped = Vec::with_capacity(inputs);
    let mut suffix = rest;
    for &unit in units {
        let Some((&name, tail)) = suffix.split_first() else {
            return Err(format!("expected {inputs} input registers then output xN"));
        };
        let (r, rest) =
            location(name, tail).map_err(|e| format!("expected {inputs} input registers: {e}"))?;
        if unit != 0 && !matches!(r, MachineLocation::X(_)) {
            return Err("view inputs require X registers".into());
        }
        if mapped.contains(&r) {
            return Err(format!("duplicate input register {r}"));
        }
        mapped.push(r);
        suffix = rest;
    }
    for &r in &mapped {
        if let MachineLocation::Lane(v, i) = r
            && !mapped.contains(&MachineLocation::Lane(v, 1 - i))
        {
            return Err(format!("both D lanes of v{v} are required as inputs"));
        }
    }

    Ok((mapped, suffix))
}

pub(super) fn outputs<'a>(
    suffix: &'a [&'a str],
    mapped: &[MachineLocation],
    fields: &mut Vec<String>,
    stores: &mut Option<ResultStores>,
) -> Result<Locations<'a>> {
    let inputs = mapped.len();
    Ok(match suffix {
        ["output", result, ops @ ..] => (vec![MachineLocation::X(reg(result, 'x', "")?)], ops),
        ["stores", name, ops @ ..] => {
            let base = reg(name, 'x', "")?;
            if mapped.contains(&MachineLocation::X(base)) {
                return Err("result base must be distinct from every input".into());
            }
            *stores = Some(ResultStores { base, count: 0 });
            (vec![], ops)
        }
        ["outputs", pairs @ ..] => {
            let mut rest = pairs;
            // @ref LLP 0046.020#revision — a field may itself be
            // called words. Only seek pins after the first quote.
            let mut results = vec![];
            while let [field, register, ops @ ..] = rest {
                if field.starts_with('"') {
                    break;
                }
                // @ref LLP 0046.033#revision — the bridge snapshots eight results.
                if results.len() == 8 {
                    return Err("expected 2–8 named register outputs".into());
                }
                if register.starts_with('"') {
                    return Err(format!("missing output register for {field}"));
                }
                if !name(field) || fields.iter().any(|f| f == *field) {
                    return Err(format!("invalid or repeated result field {field}"));
                }
                let (r, ops) = location(register, ops)?;
                if results.contains(&r) {
                    return Err(format!("duplicate output register {r}"));
                }
                fields.push(field.to_string());
                results.push(r);
                rest = ops;
            }
            if !(2..=8).contains(&results.len()) {
                return Err("expected 2–8 named register outputs".into());
            }
            (results, rest)
        }
        _ => {
            return Err(format!(
                "expected {inputs} input registers then output xN or outputs"
            ));
        }
    })
}
