// Loan the frozen Op fields in declaration order. Each pointer is
// relative to the packet, including IDs in lists of pairs and whens.
fn put(b: &mut Vec<u8>, n: u32) {
    b.extend(n.to_le_bytes())
}
// Every offset, length and count below is at most the packet's length.
// The adapter refuses a packet over 2^32 bytes through K before any K
// call, so a saturated word here never reaches K.
fn len32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}
fn string(b: &mut Vec<u8>, s: &str) -> u32 {
    let id = len32(b.len());
    put(b, len32(s.len()));
    b.extend(s.as_bytes());
    id
}
fn optional(b: &mut Vec<u8>, s: &Option<String>) -> u32 {
    s.as_deref().map_or(u32::MAX, |s| string(b, s))
}
fn sequence(b: &mut Vec<u8>, ids: &[u32]) -> u32 {
    let id = len32(b.len());
    put(b, len32(ids.len()));
    for &n in ids {
        put(b, n)
    }
    id
}
fn strings(b: &mut Vec<u8>, items: &[String]) -> u32 {
    let ids: Vec<_> = items.iter().map(|s| string(b, s)).collect();
    sequence(b, &ids)
}
fn pairs(b: &mut Vec<u8>, items: &[(String, String)]) -> u32 {
    let ids: Vec<_> = items
        .iter()
        .map(|(a, c)| {
            let left = string(b, a);
            let right = string(b, c);
            let id = len32(b.len());
            put(b, left);
            put(b, right);
            id
        })
        .collect();
    sequence(b, &ids)
}
fn packet(ops: &[Op]) -> Vec<u8> {
    let mut bytes = vec![0; 8 + 68 * ops.len()];
    let b = &mut bytes;
    b[..4].copy_from_slice(&len32(ops.len()).to_le_bytes());
    for (i, op) in ops.iter().enumerate() {
        let mut r = [0u32; 17];
        for j in [4, 5, 6, 9, 10] {
            r[j] = u32::MAX
        }
        match op {
            Op::SetDial { name, value } => {
                r[1] = string(b, name);
                r[3] = string(b, value)
            }
            Op::SetToken {
                name,
                when,
                value,
                at,
                comment,
            } => {
                r[0] = 1;
                r[1] = string(b, name);
                r[2] = pairs(b, when);
                r[3] = string(b, value);
                // Rust places a when line at at.min(len), so any position
                // past u32 lands where no position lands: at the end.
                r[4] = at.and_then(|x| x.try_into().ok()).unwrap_or(u32::MAX);
                r[5] = optional(b, comment)
            }
            Op::UnsetTokenWhen { name, when } => {
                r[0] = 2;
                r[1] = string(b, name);
                r[2] = pairs(b, when)
            }
            Op::AddToken {
                name,
                kind,
                value,
                meta,
                whens,
                comment,
                before,
            } => {
                r[0] = 3;
                r[1] = string(b, name);
                r[3] = string(b, value);
                r[5] = optional(b, comment);
                r[6] = optional(b, kind);
                r[7] = strings(b, meta);
                let ids: Vec<_> = whens
                    .iter()
                    .map(|(w, v, c)| {
                        let a = pairs(b, w);
                        let x = string(b, v);
                        let y = optional(b, c);
                        let id = len32(b.len());
                        put(b, a);
                        put(b, x);
                        put(b, y);
                        id
                    })
                    .collect();
                r[8] = sequence(b, &ids);
                r[9] = optional(b, before);
            }
            Op::RenameToken { from, to } => {
                r[0] = 4;
                r[1] = string(b, from);
                r[3] = string(b, to)
            }
            Op::RemoveToken { name } => {
                r[0] = 5;
                r[1] = string(b, name)
            }
            Op::SetParam {
                name,
                when,
                value,
                respell,
            } => {
                r[0] = 6;
                r[1] = string(b, name);
                r[2] = pairs(b, when);
                r[3] = string(b, value);
                r[10] = optional(b, respell);
            }
            Op::UnsetParam {
                name,
                when,
                respell,
            } => {
                r[0] = 7;
                r[1] = string(b, name);
                r[2] = pairs(b, when);
                r[10] = optional(b, respell)
            }
            Op::AddAxisValue {
                axis,
                value,
                before,
            } => {
                r[0] = 8;
                r[1] = string(b, axis);
                r[3] = string(b, value);
                r[9] = optional(b, before)
            }
            Op::RemoveAxisValue { axis, value } => {
                r[0] = 9;
                r[1] = string(b, axis);
                r[3] = string(b, value)
            }
            Op::AddAxis {
                name,
                values,
                under_dark,
            } => {
                r[0] = 10;
                r[1] = string(b, name);
                r[11] = strings(b, values);
                r[12] = *under_dark as u32
            }
            Op::Restore {
                line,
                remove,
                lines,
                newline,
            } => {
                r[0] = 11;
                r[13] = *line;
                r[14] = *remove;
                r[15] = strings(b, lines);
                r[16] = *newline as u32
            }
        }
        for (j, v) in r.iter().enumerate() {
            let at = 4 + 68 * i + 4 * j;
            b[at..at + 4].copy_from_slice(&v.to_le_bytes())
        }
    }
    bytes
}
fn role_bytes<'a>(rows: impl Iterator<Item = (&'a str, bool)>) -> Vec<u8> {
    let mut b = vec![];
    for (name, sys) in rows {
        b.push(sys as u8);
        string(&mut b, name);
    }
    b
}
fn role_table(v: &Vocab) -> Vec<u8> {
    role_bytes(v.roles.iter().map(|r| (r.name.as_str(), r.system)))
}
