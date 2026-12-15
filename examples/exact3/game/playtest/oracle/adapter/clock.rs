use crate::{FactValue, OrderedMap, PlaytestError, StopOn};
pub fn field(buf: &mut Vec<u8>, s: &[u8]) {
    buf.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    buf.extend(s);
}

fn fact(v: &FactValue) -> (u8, u64) {
    match v {
        FactValue::Bool(b) => (0, *b as u64),
        FactValue::Int(n) => (1, *n as u64),
        FactValue::Milli(n) => (2, *n as u64),
        FactValue::Text(_) => (3, 0),
    }
}
pub fn facts(m: &OrderedMap<String, FactValue>) -> Vec<u8> {
    let mut buf = Vec::new();
    for (key, value) in m.iter() {
        field(&mut buf, key.as_bytes());
        let (tag, x) = fact(value);
        let mut data = vec![tag];
        if let FactValue::Text(s) = value {
            data.extend(s.as_bytes());
        } else {
            data.extend(x.to_le_bytes());
        }
        field(&mut buf, &data);
    }
    buf
}

pub fn nodes<'a>(stop: &'a StopOn, buf: &mut Vec<u8>, rows: &mut Vec<&'a StopOn>, depth: u8) {
    rows.push(stop);
    let (tag, cmp, ty, n, name) = match stop {
        StopOn::Ticks(n) => (0, 0, 0, *n, ""),
        StopOn::Event(s) => (1, 0, 0, 0, s.as_str()),
        StopOn::PausedIs(b) => (2, 0, 0, *b as u64, ""),
        StopOn::FactChanged(s) => (3, 0, 0, 0, s.as_str()),
        StopOn::FactThreshold { key, cmp, value } => {
            let (ty, x) = fact(value);
            (4, *cmp as u8, ty, x, key.as_str())
        }
        StopOn::Any(a) => (5, 0, 0, a.len() as u64, ""),
    };
    buf.extend([tag, depth, cmp, ty]);
    buf.extend(n.to_le_bytes());
    field(buf, name.as_bytes());
    if depth <= crate::MAX_STOP_DEPTH as u8 {
        if let StopOn::Any(a) = stop {
            for child in a {
                nodes(child, buf, rows, depth + 1);
            }
        }
    }
}

#[cfg(not(stock))]
pub fn validate(nodes: &[u8], limit: u64) -> Result<bool, PlaytestError> {
    let code = pt::pt_validate(nodes, limit).unwrap();
    let at = (code >> 32) as usize;
    let msg = match code as u32 {
        0 => return Ok(false),
        256 => return Ok(true),
        1 => format!(
            "StopOn nesting exceeds MAX_STOP_DEPTH ({})",
            crate::MAX_STOP_DEPTH
        ),
        2 => "StopOn::Ticks(0) is refused; fix: pass ticks >= 1".into(),
        3 => {
            return Err(PlaytestError::BudgetExceeded {
                requested: u64::from_le_bytes(nodes[at + 4..at + 12].try_into().unwrap()),
                limit,
            })
        }
        4 => "FactThreshold requires FactValue::Int or FactValue::Milli".into(),
        5 => "StopOn::Any([]) is empty; fix: supply at least one predicate".into(),
        _ => unreachable!(),
    };
    Err(PlaytestError::InvalidStopCondition(msg))
}
