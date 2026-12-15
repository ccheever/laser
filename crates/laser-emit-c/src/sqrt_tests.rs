use super::*;
use laser_ir::elaborate_source;
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::fmt::Write;
use std::process::Command;

// @ref LLP 0038.010#square-root — compare with an integer midpoint,
// independently of Rust's sqrt and the C compiler. The smallest
// positive root is normal. The scaled square uses at most 106 bits.
fn expected(bits: u64) -> u64 {
    if bits << 1 == 0 || bits == f64::INFINITY.to_bits() {
        return bits;
    }
    let exponent = (bits >> 52) as i32;
    if exponent >= 2047 {
        return 0x7ff8_0000_0000_0000;
    }
    let fraction = bits & ((1 << 52) - 1);
    let m = if exponent == 0 {
        fraction
    } else {
        fraction | (1 << 52)
    };
    let e = exponent.max(1) - 1023 - 52;
    let root_e = (e + m.ilog2() as i32).div_euclid(2);
    let square = (m as u128) << (e - 2 * root_e + 104);
    let lower = square.isqrt();
    // Equality is impossible between an odd square and a multiple of four.
    let up = u64::from(square * 4 > (lower * 2 + 1).pow(2));
    (((root_e + 1022) as u64) << 52) + lower as u64 + up
}

#[test]
fn binary64_sqrt_rounds_once_in_pilot_and_c() {
    let mut m = elaborate_source(
        "roots",
        r#"
@export_abi
pub fn root(in bits: u64) -> u64 {
  return f64_to_bits(f64_sqrt(f64_from_bits(bits)))
}
"#,
    );
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    laser_verify::verify_module(&mut m);
    let mut pilot = PilotState::new(&m, 100_000);
    let mut driver = String::from("\nint main(void) {\nconst uint64_t pairs[][2] = {\n");
    let mut state = 0x589f_12dc_714e_a093u64;
    for bits in [
        0,
        1,
        2,
        3,
        0x000f_ffff_ffff_ffff,
        0x0010_0000_0000_0000,
        0x3fef_ffff_ffff_ffff,
        1.0f64.to_bits(),
        1.0f64.to_bits() + 1,
        2.0f64.to_bits(),
        4.0f64.to_bits() - 1,
        4.0f64.to_bits(),
        4.0f64.to_bits() + 1,
        f64::MAX.to_bits(),
        f64::INFINITY.to_bits(),
        0x7ff8_0000_0000_0001,
    ]
    .into_iter()
    .chain((0..512).map(|_| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state & (u64::MAX >> 1)
    }))
    .flat_map(|v| [v, v | (1 << 63)])
    {
        let ExecOutcome::Return(Val::Int(n)) = pilot.eval_fn("root", &mut [Val::Int(bits as i128)])
        else {
            panic!("no result for {bits:x}");
        };
        assert_eq!(n, expected(bits) as i128, "input {bits:x}");
        writeln!(driver, "{{UINT64_C({bits}),UINT64_C({n})}},").unwrap();
    }
    driver.push_str(
        "};\nfor (unsigned i=0; i<sizeof pairs/sizeof *pairs; i++) {
        uint64_t v;
        if (laser_root(pairs[i][0], &v) || v != pairs[i][1]) return 1;
    }\nreturn 0; }\n",
    );
    for force in [false, true] {
        let out = emit_module(
            &m,
            EmitOptions {
                force_all_checks: force,
                ..Default::default()
            },
        );
        assert_eq!(
            out.c_source
                .matches("#elif !__has_builtin(__builtin_elementwise_sqrt)")
                .count(),
            1
        );
        let path = std::env::temp_dir().join(format!("laser-sqrt-{}-{force}", std::process::id()));
        let source = format!("{}{driver}", out.c_source);
        compile_c_to_executable(&source, &path, if force { "-O0" } else { "-O3" }, force).unwrap();
        let status = Command::new(&path).status().unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(status.success(), "{status:?}");
    }
}

#[test]
fn square_root_requires_one_binary64_input() {
    for (args, code) in [
        ("n", "LSR0105"),
        ("i", "LSR0105"),
        ("", "LSR0106"),
        ("x,x", "LSR0106"),
    ] {
        let source = format!(
            "pub fn bad(in x: f64, in n: f32, in i: u32) -> f64 {{ return f64_sqrt({args}) }}"
        );
        let m = elaborate_source("negative", &source);
        assert!(
            m.diagnostics.iter().any(|d| d.code == code),
            "{args}: {:?}",
            m.diagnostics
        );
    }
}
