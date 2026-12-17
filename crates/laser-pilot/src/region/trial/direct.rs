//! @ref LLP 0046.044.005#review-revision — the private call site
//! carries typed inputs directly. Its observer independently reads
//! physical registers against the existing frame convention.
use super::super::isa::VECTOR;
use super::{Region, Result, Source, Width};
use std::fmt::Write;

fn name(r: usize) -> String {
    if r < VECTOR {
        format!("x{r}")
    } else {
        format!("v{}", r - VECTOR)
    }
}

fn saved(s: &mut String, base: usize) {
    // SP, FPCR, x19 through x29 and the preserved halves of d8..15.
    writeln!(s, "mov x17,sp\nstr x17,[x16,#{base}]").unwrap();
    writeln!(s, "mrs x17,fpcr\nstr x17,[x16,#{}]", base + 8).unwrap();
    for j in 0..11 {
        writeln!(s, "str x{},[x16,#{}]", 19 + j, base + 16 + j * 8).unwrap();
    }
    for j in 0..8 {
        writeln!(s, "str d{},[x16,#{}]", 8 + j, base + 104 + j * 8).unwrap();
    }
}

pub(super) fn observers(g: &Region, s: &mut String) {
    // Ordinary instructions exclude x16, x17 and x30. A private call
    // can use x17 to preserve x30. Check linked branches before
    // relying on the absence of a linker trampoline.
    s.push_str(
        "\n.globl _laser_enter, _laser_leave\n_laser_enter:\n\
        str x30,[x16,#1120]\nmov x17,sp\ntst x17,#15\nb.ne Lwrong\n",
    );
    saved(s, 768);
    for &(r, _) in &g.bindings {
        if r < VECTOR {
            writeln!(s, "ldr x17,[x16,#{}]\ncmp x{r},x17\nb.ne Lwrong", r * 16).unwrap();
        } else {
            for lane in 0..2 {
                writeln!(
                    s,
                    "umov x17,v{}.d[{lane}]\nldr x30,[x16,#{}]\ncmp x17,x30\nb.ne Lwrong",
                    r - VECTOR,
                    16 * r + 8 * lane
                )
                .unwrap();
            }
        }
    }
    s.push_str("ldr x30,[x16,#1120]\nret\nLwrong:\nb _laser_mismatch\n_laser_leave:\n");
    saved(s, 936);
    writeln!(
        s,
        "str x{},[x16,#1104]\nmov x17,#1\nstr x17,[x16,#1112]\nret",
        g.outputs[0].0
    )
    .unwrap();
}

// Inputs come from typed values (element counts) and live pointers.
// The observer gets its expected values from bind_frame (byte counts).
fn value(g: &Region, source: Source) -> String {
    match source {
        Source::Address(i, None) => format!("(uintptr_t)p[{i}]"),
        Source::Address(i, Some(j)) => format!("(uintptr_t)p[{i}]+v[{j}]*{}ULL", g.params[i].bytes),
        Source::Length(i, divisor) => format!("poison(v[{i}]/{divisor}u)"),
        Source::MinLength(mask) => {
            let count = (0..g.params.len())
                .rev()
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| format!("v[{i}]"))
                .reduce(|a, b| format!("lesser({b},{a})"))
                .expect("minlen includes at least two views");
            format!("poison({count})")
        }
        Source::Groups(i, j, divisor) => format!("(v[{j}]-v[{i}])/{divisor}u"),
        Source::Value(i) if g.params[i].bytes == 4 => format!("poison(v[{i}])"),
        Source::Value(i) => format!("v[{i}]"),
        Source::Pair(i, j) => format!("(Pair){{v[{i}],v[{j}]}}"),
    }
}

pub(super) fn site(g: &Region) -> Result<String> {
    let &[(out, Width::X | Width::W)] = g.outputs.as_slice() else {
        return Err("direct call needs a scalar result".into());
    };
    let mut setup = String::new();
    let mut pins = String::new();
    let mut operands = vec![r#""+&r"(observer)"#.to_owned()];
    let mut clobbers = vec![r#""x17","x30","cc","memory""#.to_owned()];
    for r in (0..24).chain(32..48) {
        let reg = name(r);
        let (ty, bank) = if r < VECTOR {
            ("uint64_t", "r")
        } else {
            ("Pair", "w")
        };
        if let Some(&(_, src)) = g.bindings.iter().find(|&&(i, _)| i == r) {
            writeln!(setup, "{ty} a{r}={};", value(g, src)).unwrap();
            writeln!(pins, r#"register {ty} k{r} __asm__("{reg}")=a{r};"#).unwrap();
            operands.push(format!(r#""+&{bank}"(k{r})"#));
        } else if r == out {
            writeln!(pins, r#"register uint64_t k{r} __asm__("{reg}");"#).unwrap();
            operands.push(format!(r#""=&r"(k{r})"#));
        } else {
            clobbers.push(format!(r#""{reg}""#));
        }
    }
    Ok(include_str!("registers.c")
        .replace("/* VALUES */", &setup)
        .replace("/* PINS */", &pins)
        .replace("/* OPERANDS */", &operands.join(","))
        .replace("/* KILLS */", &clobbers.join(","))
        .replace(
            "/* WIDTH */",
            if g.outputs[0].1 == Width::W {
                "(uint32_t)"
            } else {
                ""
            },
        )
        .replace("/* RESULT */", &format!("k{out}")))
}
