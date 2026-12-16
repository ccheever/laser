use super::*;
use laser_ir::elaborate_source;
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::fmt::Write;
use std::process::Command;

// @ref LLP 0040.000#binary32 — integer comparison to the exact midpoint.
// A finite positive binary32 square root is normal even for input 2^-149.
fn root(bits: u32) -> u32 {
    if bits << 1 == 0 || bits == 0x7f80_0000 {
        return bits;
    }
    let exp = (bits >> 23) as i32;
    if exp >= 255 {
        return 0x7fc0_0000;
    }
    let m = (bits & 0x7f_ffff) | (u32::from(exp != 0) << 23);
    let e = exp.max(1) - 127 - 23;
    let scale = (e + m.ilog2() as i32).div_euclid(2);
    let square = u64::from(m) << (e - 2 * scale + 46);
    let lower = square.isqrt();
    let up = u32::from(4 * square > (2 * lower + 1).pow(2));
    (((scale + 126) as u32) << 23) + lower as u32 + up
}

#[test]
fn binary32_preserves_signed_zero_and_rounds_once() {
    let mut m = elaborate_source(
        "binary32",
        r#"
@export_abi
pub fn bits(in x: u32) -> u32 { return f32_to_bits(f32_from_bits(x)) }
@export_abi
pub fn root(in x: u32) -> u32 { return f32_to_bits(f32_sqrt(f32_from_bits(x))) }
record Hold { x: f32 }
fn wrap(in x: f32) -> Hold { return Hold(x: x) }
@export_abi
pub fn midpoint(in one: f32) -> u32 {
    let half = f32_from_bits(0x33800000)
    let held = wrap(x: one + half)
    let rounded = f32_sqrt(f32_from_bits(0x3f800001))
    return f32_to_bits(held.x - one) | f32_to_bits(rounded - one)
}
"#,
    );
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    laser_verify::verify_module(&mut m);
    let mut pilot = PilotState::new(&m, 100_000);
    assert_eq!(
        pilot.eval_fn("midpoint", &mut [Val::Float(1.0)]),
        ExecOutcome::Return(Val::Int(0))
    );
    let mut driver = String::from("\nint main(void) {\nconst uint32_t cases[][3] = {\n");
    for exp in 0..=255 {
        for frac in [0, 1, 2, 0x3f_ffff, 0x40_0000, 0x7f_fffe, 0x7f_ffff] {
            for sign in [0, 1] {
                let word = (sign << 31) | (exp << 23) | frac;
                let bits = if exp == 255 && frac != 0 {
                    0x7fc0_0000
                } else {
                    word
                };
                let sqrt = root(word);
                for (name, want) in [("bits", bits), ("root", sqrt)] {
                    assert_eq!(
                        pilot.eval_fn(name, &mut [Val::Int(word.into())]),
                        ExecOutcome::Return(Val::Int(want.into())),
                        "{name} {word:x}"
                    );
                }
                writeln!(driver, "{{{word}u,{bits}u,{sqrt}u}},").unwrap();
            }
        }
    }
    driver.push_str(
        "};\nfor (unsigned i=0; i<sizeof cases/sizeof *cases; i++) {
        uint32_t out;
        if (laser_bits(cases[i][0], &out) || out != cases[i][1]) return 1;
        if (laser_root(cases[i][0], &out) || out != cases[i][2]) return 2;
    }
    uint32_t out;
    if (laser_midpoint(1.0f, &out) || out != 0) return 3;
    return 0; }\n",
    );
    for force in [false, true] {
        let source = emit_module(
            &m,
            EmitOptions {
                force_all_checks: force,
                ..Default::default()
            },
        )
        .c_source;
        assert!(source.contains("__builtin_elementwise_sqrt((float)"));
        let path =
            std::env::temp_dir().join(format!("laser-binary32-{}-{force}", std::process::id()));
        compile_c_to_executable(
            &format!("{source}{driver}"),
            &path,
            if force { "-O0" } else { "-O3" },
            force,
        )
        .unwrap();
        let status = Command::new(&path).status().unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(status.success(), "{status:?}");
    }
}

#[test]
fn binary32_intrinsics_reject_implicit_conversions_and_wrong_arity() {
    for (name, result, arg, bad) in [
        ("f32_sqrt", "f32", "x", "d"),
        ("f32_to_bits", "u32", "x", "i"),
        ("f32_from_bits", "f32", "i", "x"),
    ] {
        for (args, code) in [
            (bad.into(), "LSR0105"),
            (String::new(), "LSR0106"),
            (format!("{arg},{arg}"), "LSR0106"),
        ] {
            let source = format!(
                "pub fn bad(in x: f32, in d: f64, in i: u32) -> {result} {{ return {name}({args}) }}"
            );
            let m = elaborate_source("bad", &source);
            assert!(
                m.diagnostics.iter().any(|d| d.code == code),
                "{source} {:?}",
                m.diagnostics
            );
        }
    }
}
