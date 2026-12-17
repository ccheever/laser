//! @ref LLP 0046.044#a-bounded-hardware-trial — spell only typed
//! operands. Labels, comments, names and source text never pass through.
use super::super::isa::{C, Logic, Mode, Op, Test, VECTOR, Width, Z};
use super::{Address, Region, Result};
use std::fmt::Write;

fn op(i: Op) -> String {
    use Op::*;
    let vec = |r: usize| format!("v{}.16b", r - VECTOR);
    let reg = |r, w| match w {
        Width::X => format!("x{r}"),
        Width::W => format!("w{r}"),
        Width::Q => format!("q{}", r - VECTOR),
    };
    match i {
        Ret => "ret".into(),
        Branch(test, to) => {
            let branch = match test {
                Test::Always => "b".to_owned(),
                Test::Bit(f, v) => match (f, v) {
                    (Z, true) => "b.eq",
                    (Z, false) => "b.ne",
                    (C, true) => "b.hs",
                    (C, false) => "b.lo",
                    _ => unreachable!(),
                }
                .to_owned(),
                Test::Zero(r, w, z) => format!("{} {},", if z { "cbz" } else { "cbnz" }, reg(r, w)),
                Test::BitZero(r, k, z) => format!("{} x{r}, #{k},", if z { "tbz" } else { "tbnz" }),
            };
            format!("{branch} Lpc{to}")
        }
        Move(d, k) => format!("mov x{d}, #{k}"),
        Splat(d, k) => format!("movi {}, #{k}", vec(d)),
        Insert(d, a, n) => format!("ins v{}.d[{n}], x{a}", d - VECTOR),
        Extract(d, a, n) => format!("umov x{d}, v{}.d[{n}]", a - VECTOR),
        Lsl(d, a, b) => format!("lsl x{d}, x{a}, x{b}"),
        Add(d, a, b, k) => format!("add x{d}, x{a}, x{b}, lsl #{k}"),
        AddImm(d, a, k) => format!("add x{d}, x{a}, #{k}"),
        Lsr(d, a, k) => format!("lsr w{d}, w{a}, #{k}"),
        Sub(d, a, k, flags) => format!("{} x{d}, x{a}, #{k}", if flags { "subs" } else { "sub" }),
        Cmp(a, b) => format!("cmp w{a}, w{b}"),
        Cmn(a, k) => format!("cmn w{a}, #{k}"),
        Bits(logic, w, d, a, b) => {
            let name = match logic {
                Logic::Or => "orr",
                Logic::And => "and",
                Logic::Bic => "bic",
                Logic::Xor => "eor",
            };
            let f = |r| if w == Width::Q { vec(r) } else { reg(r, w) };
            format!("{name} {}, {}, {}", f(d), f(a), f(b))
        }
        Lanes(v) => v.text(),
        Memory(m) if let super::super::isa::Layout::Tuple { fields, lane, .. } = m.layout => {
            m.structure_text(fields, lane)
        }
        Memory(m) => {
            let side = if m.load { "ld" } else { "st" };
            let w = match m.bytes {
                1 | 4 => Width::W,
                8 => Width::X,
                16 => Width::Q,
                _ => unreachable!(),
            };
            let args = match m.pair() {
                Some(b) => format!("p {}, {}", reg(m.a, w), reg(b, w)),
                None if m.bytes == 8 && m.a >= VECTOR => format!("r d{}", m.a - VECTOR),
                None => format!("{} {}", if m.bytes == 1 { "rb" } else { "r" }, reg(m.a, w)),
            };
            let (r, d) = (m.base, m.delta);
            let address = match m.mode {
                Mode::Offset if d == 0 => format!("[x{r}]"),
                Mode::Offset => format!("[x{r}, #{d}]"),
                Mode::Pre => format!("[x{r}, #{d}]!"),
                Mode::Post => format!("[x{r}], #{d}"),
            };
            format!("{side}{args}, {address}")
        }
    }
}

fn slot(r: usize) -> String {
    let reg = if r < VECTOR {
        format!("x{r}")
    } else {
        format!("q{}", r - VECTOR)
    };
    format!("{reg}, [x16, #{}]", 1024 + 16 * r)
}

// @ref LLP 0046.044.005#proposal — omit the frame adapter. The
// caller provides all binding registers and consumes the result.
pub(super) fn leaf(region: &Region) -> String {
    let mut s = String::from(
        ".text\n.p2align 2\n.globl _laser_trial, _trial_begin, _trial_end\n_trial_begin:\n_laser_trial:\n",
    );
    if let Some(layout) = &region.calls {
        layout.assembly(&mut s, op);
    } else {
        for (pc, i) in region.code.iter().enumerate() {
            writeln!(s, "Lpc{pc}:\n{}", op(i.op)).unwrap();
        }
    }
    s.push_str("_trial_end:\n");
    s
}

// x16 is the frame, x19 the remaining trace slots, x23 the next
// slot and x24 the status. No branches outside this function, calls
// in the graph, stack traffic in the graph, or touching x18.
pub(super) fn emit(region: &Region, exact: bool) -> Result<String> {
    let mut s = String::from(
        r#".text
.p2align 2
.globl _laser_trial, _trial_begin, _trial_end
_trial_begin:
_laser_trial:
stp x29,x30,[sp,#-64]!
mov x29,sp
stp x19,x20,[sp,#16]
stp x21,x22,[sp,#32]
stp x23,x24,[sp,#48]
mov x16,x0
mov x19,x1
mov x23,x2
mov x24,#0
"#,
    );
    for &(r, _) in &region.bindings {
        writeln!(s, "ldr {}", slot(r)).unwrap();
    }
    s.push_str("bl Lpc0\ncbnz x24,Lrestore\n");
    for &(r, _) in &region.outputs {
        writeln!(s, "str {}", slot(r)).unwrap();
    }
    s.push_str(
        r#"Lrestore:
str x19,[x16,#1792]
mov x0,x24
ldp x23,x24,[sp,#48]
ldp x21,x22,[sp,#32]
ldp x19,x20,[sp,#16]
ldp x29,x30,[sp],#64
ret
Lempty:
mov x24,#1
ret
Lrange:
mov x24,#2
ret
"#,
    );
    for (pc, i) in region.code.iter().enumerate() {
        if exact {
            writeln!(s, "Lpc{pc}:\n{}", op(i.op)).unwrap();
            continue;
        }
        writeln!(s, "Lpc{pc}:\ncbz x19,Lempty\nsub x19,x19,#1\nmov x17,#{pc}").unwrap();
        let access = region.address(pc)?;
        if let Some(Address { arg, base, .. }) = access {
            writeln!(
                s,
                "ldr x20,[x16,#{}]\nldr x21,[x16,#{}]",
                arg * 16,
                arg * 16 + 8
            )
            .unwrap();
            if matches!(i.op, Op::Memory(_)) {
                writeln!(s, "sub x22,x{base},x20\norr x17,x17,x22,lsl #16").unwrap();
            }
        }
        s.push_str("str x17,[x23],#8\n");
        if let Some(Address { base, .. }) = access {
            // This checks the input cursor even when it will be
            // overwritten. The permitted high endpoint is one past.
            writeln!(s, "mrs x17,nzcv\nsubs x22,x{base},x20\nb.lo Lrange").unwrap();
            if let Op::Memory(m) = i.op
                && m.delta < 0
            {
                writeln!(s, "cmp x22,#{}\nb.lo Lrange", -m.delta).unwrap();
            }
            writeln!(s, "subs x22,x21,x{base}\nb.lo Lrange").unwrap();
            match i.op {
                Op::Add(_, _, b, k) => {
                    writeln!(s, "lsr x22,x22,#{k}\ncmp x22,x{b}\nb.lo Lrange").unwrap();
                }
                Op::AddImm(_, _, k) => {
                    writeln!(s, "cmp x22,#{k}\nb.lo Lrange").unwrap();
                }
                Op::Memory(m) => {
                    let n = (m.size() as i32 + m.offset()).max(m.delta).max(0);
                    if n > 4095 {
                        writeln!(s, "mov x20,#{n}\ncmp x22,x20\nb.lo Lrange").unwrap();
                    } else if n > 0 {
                        writeln!(s, "cmp x22,#{n}\nb.lo Lrange").unwrap();
                    }
                }
                _ => unreachable!(),
            }
            s.push_str("msr nzcv,x17\n");
        }
        writeln!(s, "{}", op(i.op)).unwrap();
    }
    s.push_str("_trial_end:\n");
    Ok(s)
}

// @ref LLP 0046.044.004#review-revision — outside trial_begin..trial_end.
// Observe the live caller registers rather than substituting a test value.
// A broken return or stack also invalidates the private process.
pub(super) fn caller_probe(s: &mut String) {
    s.push_str(
        "\n.text\n.p2align 2\n.globl _laser_probe\n_laser_probe:\n\
        stp x29,x30,[sp,#-192]!\nmov x29,sp\n\
        mov x9,sp\ntst x9,#15\nb.ne Lbroken\n\
        mrs x10,fpcr\nstp x9,x10,[sp,#16]\n",
    );
    for i in 0..10 {
        writeln!(s, "str x{},[sp,#{}]", 19 + i, 32 + 8 * i).unwrap();
    }
    for i in 0..8 {
        writeln!(s, "str d{},[sp,#{}]", 8 + i, 112 + 8 * i).unwrap();
    }
    s.push_str(
        "bl _laser_trial\nldp x9,x10,[sp,#16]\n\
        cmp sp,x9\nb.ne Lbroken\ncmp x9,x29\nb.ne Lbroken\n\
        mrs x11,fpcr\ncmp x10,x11\nb.ne Lbroken\n",
    );
    for i in 0..10 {
        writeln!(
            s,
            "ldr x9,[sp,#{}]\ncmp x9,x{}\nb.ne Lbroken",
            32 + 8 * i,
            19 + i
        )
        .unwrap();
    }
    for i in 0..8 {
        writeln!(
            s,
            "ldr x9,[sp,#{}]\nfmov x10,d{}\ncmp x9,x10\nb.ne Lbroken",
            112 + 8 * i,
            8 + i
        )
        .unwrap();
    }
    s.push_str("ldp x29,x30,[sp],#192\nret\nLbroken:\nb _abort\n");
}
