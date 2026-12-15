use super::*;
use laser_ir::elaborate_source;
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::{fmt::Write, process::Command};

// @ref LLP 0040.000#numeric-conversions — probe both sides of a half
// and both sides of each destination limit, including unrepresentable MAX.
fn inputs() -> Vec<u64> {
    let mut bits = vec![
        0,
        1,
        0x000f_ffff_ffff_ffff,
        0x7ff0_0000_0000_0001,
        0x7fff_ffff_ffff_ffff,
    ];
    for x in [
        0.5,
        1.,
        1.5,
        2.5,
        31.5,
        127.5,
        1023.5,
        65535.5,
        i32::MAX as f64,
        -(i32::MIN as f64),
        2f64.powi(52),
        2f64.powi(53),
        2f64.powi(63),
        f64::INFINITY,
    ] {
        bits.extend((x.to_bits() - 2)..=(x.to_bits() + 2));
    }
    for x in [1u64 << 31, 1 << 53, 1 << 54, 1 << 62, 1 << 63] {
        for offset in [0, 1, 2, 3, 511, 512, 513, 1023, 1024, 1025] {
            bits.extend([x - offset, x + offset]);
        }
    }
    let mut seed = 0xa345_8890_12fa_7e5au64;
    for _ in 0..512 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        bits.push(seed);
    }
    bits.into_iter()
        .flat_map(|b| [b & (u64::MAX >> 1), b | (1u64 << 63)])
        .collect()
}

#[test]
fn saturate_round_and_convert_in_both_directions() {
    let mut m = elaborate_source(
        "numeric",
        r#"
@export_abi
pub fn small(in bits: u64) -> i32 { return f64_to_i32_sat(f64_from_bits(bits)) }
@export_abi
pub fn large(in bits: u64) -> i64 { return f64_to_i64_sat(f64_from_bits(bits)) }
@export_abi
pub fn nearest(in bits: u64) -> u64 { return f64_to_bits(f64_round(f64_from_bits(bits))) }
@export_abi
pub fn wide(in x: i64) -> u64 { return f64_to_bits(i64_to_f64(x)) }
"#,
    );
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    laser_verify::verify_module(&mut m);
    let mut pilot = PilotState::new(&m, 1_000_000);
    let mut driver = String::from("\nint main(void) {\nstatic const uint64_t rows[][5] = {\n");
    // Literal witnesses are independent of the casts implementing Pilot.
    // The bitcast canonicalizes NaNs. The arithmetic itself need not.
    for (bits, round, i32_result, i64_result) in [
        (0xbfdfffffffffffffu64, 0x8000000000000000u64, 0i32, 0i64),
        (0x3fe0000000000000, 0x3ff0000000000000, 0, 0),
        (0xbff8000000000000, 0xc000000000000000, -1, -1),
        (0x43e0000000000000, 0x43e0000000000000, i32::MAX, i64::MAX),
        (0xc3e0000000000000, 0xc3e0000000000000, i32::MIN, i64::MIN),
        (0x7ff0000000000001, 0x7ff8000000000000, 0, 0),
    ] {
        for (name, expected) in [
            ("nearest", round as i128),
            ("small", i32_result as i128),
            ("large", i64_result as i128),
        ] {
            let got = pilot.eval_fn(name, &mut [Val::Int(bits as i128)]);
            assert_eq!(got, ExecOutcome::Return(Val::Int(expected)));
        }
    }
    for (n, expected) in [
        (9_007_199_254_740_993i64, 0x4340000000000000u64),
        (9_007_199_254_740_995, 0x4340000000000002),
        (-9_007_199_254_740_993, 0xc340000000000000),
        (-9_007_199_254_740_995, 0xc340000000000002),
    ] {
        let got = pilot.eval_fn("wide", &mut [Val::Int(n as i128)]);
        assert_eq!(got, ExecOutcome::Return(Val::Int(expected as i128)));
    }
    for bits in inputs() {
        let x = f64::from_bits(bits);
        let signed = bits as i64;
        let rounded = if x.is_nan() {
            0x7ff8_0000_0000_0000
        } else {
            x.round().to_bits()
        };
        let wide = (signed as f64).to_bits();
        let small = x as i32;
        let large = x as i64;
        for (name, input, expected) in [
            ("small", bits as i128, small as i128),
            ("large", bits as i128, large as i128),
            ("nearest", bits as i128, rounded as i128),
            ("wide", signed as i128, wide as i128),
        ] {
            let got = pilot.eval_fn(name, &mut [Val::Int(input)]);
            assert_eq!(
                got,
                ExecOutcome::Return(Val::Int(expected)),
                "{name} {bits:x}"
            );
        }
        writeln!(
            driver,
            "{{UINT64_C({bits}),UINT64_C({}),UINT64_C({}),UINT64_C({rounded}),UINT64_C({wide})}},",
            small as u64, large as u64
        )
        .unwrap();
    }
    driver.push_str(
        "};
        for (unsigned i = 0; i < sizeof rows / sizeof *rows; i++) {
            const uint64_t *p = rows[i];
            int32_t s;
            int64_t l, input;
            uint64_t v;
            memcpy(&input, p, sizeof input);
            if (laser_small(p[0], &s) || (uint64_t)s != p[1]) return 1;
            if (laser_large(p[0], &l) || (uint64_t)l != p[2]) return 2;
            if (laser_nearest(p[0], &v) || v != p[3]) return 3;
            if (laser_wide(input, &v) || v != p[4]) return 4;
        }
        return 0; }\n",
    );
    for force in [true, false] {
        let out = emit_module(
            &m,
            EmitOptions {
                force_all_checks: force,
                ..Default::default()
            },
        );
        let path =
            std::env::temp_dir().join(format!("laser-conversions-{}-{force}", std::process::id()));
        for portable in [false, true] {
            let switch = if portable {
                "#define LASER_PORTABLE_ROUND 1\n"
            } else {
                ""
            };
            let source = format!("{switch}{}{driver}", out.c_source);
            compile_c_to_executable(&source, &path, if force { "-O0" } else { "-O3" }, force)
                .unwrap();
            let status = Command::new(&path).status().unwrap();
            std::fs::remove_file(&path).unwrap();
            assert!(status.success(), "{status:?}");
        }
    }
}

#[test]
fn conversions_require_exactly_one_correctly_typed_argument() {
    for (name, ret) in [
        ("f64_to_i32_sat", "i32"),
        ("f64_to_i64_sat", "i64"),
        ("i64_to_f64", "f64"),
        ("f64_round", "f64"),
    ] {
        for (args, code) in [
            ("n", "LSR0105"),
            ("i", "LSR0105"),
            ("", "LSR0106"),
            ("n,n", "LSR0106"),
        ] {
            let source =
                format!("pub fn bad(in n: f32, in i: u32) -> {ret} {{ return {name}({args}) }}");
            let m = elaborate_source("negative", &source);
            assert!(
                m.diagnostics.iter().any(|d| d.code == code),
                "{source}: {:?}",
                m.diagnostics
            );
        }
    }
}
