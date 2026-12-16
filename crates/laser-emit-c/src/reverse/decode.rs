//! @ref LLP 0046.041#revision — decode actual instruction words.
//! At every trip the initial cursors point one row beyond all legal
//! accesses. Each must advance exactly once to the current row.
use super::{BinOp, ONES, ReverseLoop, Step, Terms, Word};

fn vector(x: u32) -> Result<usize, String> {
    match x & 31 {
        i @ (0..=7 | 16..=31) => Ok(i as usize),
        _ => Err("preserved vector in reverse leaf".into()),
    }
}

fn read(reg: &[Option<[Word; 2]>; 32], i: usize) -> Result<[Word; 2], String> {
    reg[i].ok_or_else(|| format!("reverse reads v{i} before definition"))
}

pub(super) fn step(spec: &ReverseLoop, terms: &mut Terms, take: bool) -> Result<Step, String> {
    let mut step = Step::initial(spec);
    let n = spec.edits().len();
    let [entry, body @ .., back, 0xd65f03c0] = spec.words() else {
        return Err("invalid reverse exit".into());
    };
    let counter = spec.count_reg();
    let delta = |w: u32| ((w << 8) as i32) >> 13;
    if entry & 0xff00001f != 0xb4000000 | counter as u32
        || delta(*entry) != body.len() as i32 + 2
        || delta(*back) != -(body.len() as i32)
    {
        return Err("invalid reverse branch target".into());
    }
    let flags = if back & 0xff00001f == 0x54000001 {
        true
    } else if back & 0xff00001f == 0xb5000000 | counter as u32 {
        false
    } else {
        return Err("invalid reverse branch condition".into());
    };
    let mut reg = [None; 32];
    for (i, lanes) in step.state.chunks_exact(2).enumerate() {
        reg[i] = Some([lanes[0], lanes[1]]);
    }
    let mut moved = vec![false; n];
    let mut written = vec![false; n];
    let mut count = 0;
    let branch = spec
        .source()
        .map(|_| super::indexed::decode(body, n))
        .transpose()?;
    for (pc, &w) in body.iter().enumerate() {
        if let Some(b) = &branch {
            step.field = Some(b.field);
            if pc >= b.start && pc < b.common {
                if !take || pc < b.start + 7 {
                    continue;
                }
                if pc == b.start + 7 {
                    let a = vector(w)?;
                    let b = vector(w >> 10)?;
                    if a == b {
                        return Err("aliased indexed load".into());
                    }
                    let [p, q, r, s] = super::INDEXED;
                    reg[a] = Some([p, q]);
                    reg[b] = Some([r, s]);
                    continue;
                }
                if !matches!(w >> 24, 0x4e | 0x6e) {
                    return Err("expected pure indexed operation".into());
                }
            }
        }
        let dst = (w & 31) as usize;
        let base = ((w >> 5) & 31) as usize;
        if matches!(w >> 24, 0xd1 | 0xf1) {
            let imm = (w >> 10) & 4095;
            if dst != base || w & 0x00c00000 != 0 {
                return Err("invalid reverse subtract".into());
            }
            if dst == counter && imm == 1 && (w >> 24 == 0xf1) == flags {
                count += 1;
            } else if dst < n && imm == 32 && w >> 24 == 0xd1 && !moved[dst] {
                moved[dst] = true;
            } else {
                return Err("invalid reverse cursor or count update".into());
            }
            continue;
        }
        if w >> 24 == 0xad {
            let a = vector(w)?;
            let b = vector(w >> 10)?;
            if base >= n {
                return Err("invalid reverse memory base".into());
            }
            let displacement = (((w << 10) as i32) >> 25) * 16;
            let update = w & (1 << 23) != 0;
            let load = w & (1 << 22) != 0;
            if displacement != if moved[base] { 0 } else { -32 } || (update && moved[base]) {
                return Err("reverse access outside current row or repeated update".into());
            }
            moved[base] |= update;
            if load {
                if a == b {
                    return Err("overlapping reverse load destinations".into());
                }
                let [p, q, r, s] = step.columns[base];
                reg[a] = Some([p, q]);
                reg[b] = Some([r, s]);
            } else {
                if !spec.edits()[base] || written[base] {
                    return Err("duplicate or unauthorized reverse store".into());
                }
                written[base] = true;
                let [p, q] = read(&reg, a)?;
                let [r, s] = read(&reg, b)?;
                step.columns[base] = [p, q, r, s];
            }
            continue;
        }
        let (op, clear) = match w & 0xffe0fc00 {
            0x4e201c00 => (BinOp::BitAnd, false),
            0x4e601c00 => (BinOp::BitAnd, true),
            0x4ea01c00 => (BinOp::BitOr, false),
            0x6e201c00 => (BinOp::BitXor, false),
            _ => return Err("unknown instruction in reverse step".into()),
        };
        let x = read(&reg, vector(w >> 5)?)?;
        let y = read(&reg, vector(w >> 16)?)?;
        reg[vector(w)?] = Some(std::array::from_fn(|i| {
            let rhs = if clear {
                terms.op(BinOp::BitXor, y[i], ONES)
            } else {
                y[i]
            };
            terms.op(op, x[i], rhs)
        }));
    }
    if count != 1 || moved.contains(&false) || written != spec.edits() {
        return Err("incomplete reverse count, cursor or write coverage".into());
    }
    for (i, out) in step.state.chunks_exact_mut(2).enumerate() {
        out.copy_from_slice(&read(&reg, i)?);
    }
    Ok(step)
}
