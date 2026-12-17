//! @ref LLP 0046.044#a-bounded-hardware-trial — independently lay out
//! the entire expected linked symbol, including its private bridge.
//! No layout, relocation, operand spelling or code bytes from assembly.rs.
use super::super::isa::{Mode, Op, Test, VECTOR, Width};
use super::{Address, Region, Result, Source};

// Collect every possible origin reaching each scalar register by
// walking typed successors. Deliberately do not read the flow report,
// the liveness analysis, the span proposals or the emitter's guards.
pub(super) fn origins(g: &Region) -> Result<Vec<Option<Address>>> {
    use Op::*;
    const VALUE: u128 = 1 << 64;
    const UNSET: u128 = 1 << 65;
    if g.params.len() > 64 {
        return Err("too many trial arguments".into());
    }
    let mut initial = [UNSET; 16];
    for &(r, s) in &g.bindings {
        if r < 16 {
            initial[r] = match s {
                Source::Address(i, _) => 1 << i,
                _ => VALUE,
            };
        }
    }
    let mut states = vec![None; g.code.len()];
    states[0] = Some(initial);
    let mut pending = std::collections::VecDeque::from([0]);
    let mut guards = vec![None; states.len()];
    while let Some(pc) = pending.pop_front() {
        let mut s = states[pc].unwrap();
        let op = g.code[pc].op;
        let bad = || format!("invalid physical loan at +{}", pc * 4);
        let data = |r: usize| {
            if r >= 16 || s[r] == VALUE {
                Ok(())
            } else {
                Err(bad())
            }
        };
        let address = |r: usize, store: bool| -> Result<Address> {
            let bits = s[r];
            if bits >= VALUE || !bits.is_power_of_two() {
                return Err(bad());
            }
            let arg = bits.trailing_zeros() as usize;
            if !g.params[arg].slice || store && !g.params[arg].edit {
                return Err(bad());
            }
            Ok(Address { base: r, arg })
        };
        match op {
            Add(d, a, ..) | AddImm(d, a, _) => {
                if let Add(_, _, b, _) = op {
                    data(b)?;
                }
                if s[a] != VALUE {
                    guards[pc] = Some(address(a, false)?);
                }
                s[d] = s[a];
            }
            Memory(m) => {
                guards[pc] = Some(address(m.base, !m.load)?);
                if m.load {
                    for d in m.registers() {
                        if d < 16 {
                            s[d] = VALUE;
                        }
                    }
                } else {
                    for r in m.registers() {
                        data(r)?;
                    }
                }
            }
            Sub(d, a, ..) | Lsr(d, a, _) => {
                data(a)?;
                s[d] = VALUE;
            }
            Bits(_, Width::X, d, a, b) | Lsl(d, a, b) => {
                data(a)?;
                data(b)?;
                s[d] = VALUE;
            }
            Move(d, _) | Extract(d, ..) => s[d] = VALUE,
            Cmp(a, b) => {
                data(a)?;
                data(b)?;
            }
            Insert(_, a, _) | Cmn(a, _) | Branch(Test::Zero(a, ..) | Test::BitZero(a, ..), _) => {
                data(a)?
            }
            Ret => {
                for &(r, _) in &g.outputs {
                    data(r)?;
                }
                continue;
            }
            Bits(_, Width::W, ..) => return Err("unexpected W logic".into()),
            Branch(..) | Lanes(..) | Splat(..) | Bits(_, Width::Q, ..) => {}
        }
        let mut visit = |to: usize| -> Result<()> {
            let dest = states
                .get_mut(to)
                .ok_or_else(|| format!("trial falls off at +{}", pc * 4))?;
            let mut merged = s;
            if let Some(old) = dest {
                for (x, y) in merged.iter_mut().zip(old.iter()) {
                    *x |= *y;
                }
            }
            if *dest != Some(merged) {
                *dest = Some(merged);
                pending.push_back(to);
            }
            Ok(())
        };
        if let Branch(test, to) = op {
            visit(to)?;
            if matches!(test, Test::Always) {
                continue;
            }
        }
        visit(pc + 1)?;
    }
    if states.iter().any(Option::is_none) {
        return Err("unreachable trial word".into());
    }
    Ok(guards)
}

fn branch(template: u32, from: usize, to: usize, width: u32) -> Result<u32> {
    let d = to as i64 - from as i64;
    let half = 1i64 << (width - 1);
    if !(-half..half).contains(&d) {
        return Err(format!(
            "expanded branch at word {from} to {to} exceeds {width} bits"
        ));
    }
    let shift = if width == 26 { 0 } else { 5 };
    let mask = ((1u32 << width) - 1) << shift;
    Ok((template & !mask) | (d as u32) << shift & mask)
}
fn bridge(r: usize, load: bool) -> u32 {
    let (op, reg, unit) = if r < VECTOR {
        (0xf9000000, r, 8)
    } else {
        (0x3d800000, r - VECTOR, 16)
    };
    op | u32::from(load) << 22 | (((1024 + 16 * r) / unit) as u32) << 10 | 16 << 5 | reg as u32
}
pub(super) fn words(g: &Region, exact: bool) -> Result<Vec<u32>> {
    // Save FP/LR and x19..24 on a 64-byte frame. Call the private
    // graph with x16 = context, x19 = allowance, x23 = trace.
    let mut w = vec![
        0xa9bc7bfd, 0x910003fd, 0xa90153f3, 0xa9025bf5, 0xa90363f7, 0xaa0003f0, 0xaa0103f3,
        0xaa0203f7, 0xd2800018,
    ];
    for &(r, _) in &g.bindings {
        w.push(bridge(r, true));
    }
    let call = w.len();
    w.extend([0, 0]);
    for &(r, _) in &g.outputs {
        w.push(bridge(r, false));
    }
    w[call + 1] = branch(0xb5000018, call + 1, w.len(), 19)?;
    w.extend([
        0xf9038213, 0xaa1803e0, 0xa94363f7, 0xa9425bf5, 0xa94153f3, 0xa8c47bfd, 0xd65f03c0,
    ]);
    let empty = w.len();
    let range = empty + 2;
    w.extend([0xd2800038, 0xd65f03c0, 0xd2800058, 0xd65f03c0]);
    w[call] = branch(0x94000000, call, w.len(), 26)?;
    let guards = origins(g)?;
    if exact {
        w.extend(g.code.iter().map(|i| i.word));
        return Ok(w);
    }
    let mut labels = vec![];
    let mut jumps = vec![];
    for (pc, i) in g.code.iter().enumerate() {
        labels.push(w.len());
        w.push(branch(0xb4000013, w.len(), empty, 19)?);
        w.extend([0xd1000673, 0xd2800011 + (pc as u32) * 32]);
        let check = guards[pc];
        if let Some(a) = check {
            let slot = 2 * a.arg as u32;
            w.extend([0xf9400214 + slot * 1024, 0xf9400215 + (slot + 1) * 1024]);
            if matches!(i.op, Op::Memory(_)) {
                w.extend([0xcb140016 + 32 * a.base as u32, 0xaa164231]);
            }
        }
        w.push(0xf80086f1);
        if let Some(a) = check {
            let r = a.base as u32;
            let low = |w: &mut Vec<u32>| -> Result<()> {
                w.push(branch(0x54000003, w.len(), range, 19)?);
                Ok(())
            };
            let limit = |w: &mut Vec<u32>, k: u32| -> Result<()> {
                if k > u16::MAX as u32 {
                    return Err("unrepresentable guard extent".into());
                }
                if k > 4095 {
                    w.extend([0xd2800014 + k * 32, 0xeb1402df]);
                } else {
                    w.push(0xf10002df + (k << 10));
                }
                low(w)
            };
            // Require (cursor - lo) >= magnitude of the backwards
            // reach, then (hi - cursor) >= the forward reach. Both
            // unsigned differences must themselves be defined.
            w.extend([0xd53b4211, 0xeb140016 + r * 32]);
            low(&mut w)?;
            if let Op::Memory(m) = i.op {
                let backwards = 0.min(m.delta);
                if backwards < 0 {
                    limit(&mut w, backwards.unsigned_abs())?;
                }
            }
            w.push(0xeb0002b6 + (r << 16));
            low(&mut w)?;
            match i.op {
                Op::Memory(m) => {
                    // @ref LLP 0048.006#revision — independently size the
                    // guarded interval from the opcode, including LD1 lists.
                    let width = match m.layout {
                        super::super::isa::Layout::Plain(b) => {
                            m.bytes * if b.is_some() { 2 } else { 1 }
                        }
                        super::super::isa::Layout::Tuple { .. } => {
                            let count = match i.word >> 12 & 15 {
                                7 => 1,
                                8 | 10 => 2,
                                4 | 6 => 3,
                                0 | 2 => 4,
                                _ => return Err("invalid structure opcode".into()),
                            };
                            count * if i.word & (1 << 30) != 0 { 16 } else { 8 }
                        }
                    } as i32;
                    let upper = width
                        + if matches!(m.mode, Mode::Post) {
                            0
                        } else {
                            m.delta
                        };
                    let wb = if matches!(m.mode, Mode::Offset) {
                        0
                    } else {
                        m.delta
                    };
                    if upper.max(wb) > 0 {
                        limit(&mut w, upper.max(wb) as u32)?;
                    }
                }
                Op::AddImm(_, _, k) => limit(&mut w, k)?,
                Op::Add(_, _, b, k) => {
                    w.extend([0xd340fed6 + (k << 16), 0xeb0002df + ((b as u32) << 16)]);
                    low(&mut w)?;
                }
                _ => return Err("unexpected guard".into()),
            }
            w.push(0xd51b4211);
        }
        if let Op::Branch(test, to) = i.op {
            let width = match test {
                Test::BitZero(..) => 14,
                Test::Always => 26,
                _ => 19,
            };
            // A malformed source word cannot be repaired by relocation.
            if branch(i.word, pc, to, width)? != i.word {
                return Err(format!("wrong source branch at +{}", pc * 4));
            }
            jumps.push((w.len(), to, width));
        }
        w.push(i.word);
    }
    for (from, to, width) in jumps {
        w[from] = branch(w[from], from, labels[to], width)?;
    }
    Ok(w)
}
