use super::*;
use laser_ir::elaborate_source;
use laser_pilot::{ExecOutcome, PilotState, Val};
use std::process::Command;

// @ref LLP 0041.000#trial-rules — the verifier only receives folded
// values. Compare both execution paths against independent bit patterns.
// @ref LLP 0041.001#trial-rules — a signed zero is observable via bits.
#[test]
fn checked_constants_agree_with_pilot_and_native() {
    let mut m = elaborate_source(
        "const_bits",
        r#"
const ALL: u64 = 18446744073709551615
const PRODUCT: u64 = ALL *% ALL
const SIGN: i32 = 1 << 31
const NEGATIVE: f32 = -0.0
const SMALL: f32 = 1.401298464324817e-45
const COEFF: f32 = 0.01
const TINY: f64 = 4.9406564584124654e-324
@export_abi
pub fn dynamic(in x: u64) -> u64 { return x *% x }
@export_abi
pub fn square() -> u64 { return PRODUCT }
@export_abi
pub fn shift(in x: i32) -> i32 { return x << 31 }
@export_abi
pub fn highbit() -> i32 { return SIGN }
@export_abi
pub fn tiny() -> u64 { return f64_to_bits(TINY) }
@export_abi
pub fn zero() -> u32 { return f32_to_bits(NEGATIVE) }
@export_abi
pub fn small() -> u32 { return f32_to_bits(SMALL) }
@export_abi
pub fn coeff() -> u32 { return f32_to_bits(COEFF) }
@export_abi
pub fn shadow(in COEFF: f32) -> u32 { return f32_to_bits(COEFF) }
"#,
    );
    assert!(!m.has_errors(), "{:?}", m.diagnostics);
    laser_verify::verify_module(&mut m);
    let mut pilot = PilotState::new(&m, 100000);
    for (name, value) in [
        ("square", 1),
        ("highbit", -2147483648),
        ("tiny", 1),
        ("zero", 0x80000000),
        ("small", 1),
        ("coeff", 0x3c23d70a),
    ] {
        assert_eq!(
            pilot.eval_fn(name, &mut []),
            ExecOutcome::Return(Val::Int(value)),
            "{name}"
        );
    }
    assert_eq!(
        pilot.eval_fn("dynamic", &mut [Val::Int(u64::MAX as i128)]),
        ExecOutcome::Return(Val::Int(1))
    );
    assert_eq!(
        pilot.eval_fn("shift", &mut [Val::Int(1)]),
        ExecOutcome::Return(Val::Int(-2147483648))
    );
    assert_eq!(
        pilot.eval_fn("shadow", &mut [Val::Float(1.)]),
        ExecOutcome::Return(Val::Int(0x3f800000))
    );
    let driver = r#"
int main(void) {
    uint64_t v, w;
    int32_t s, t;
    uint32_t u;
    if (laser_square(&v) || v!=1 || laser_dynamic(UINT64_MAX,&w) || v!=w) return 1;
    if (laser_highbit(&s) || s!=INT32_MIN || laser_shift(1,&t) || t!=s) return 2;
    if (laser_zero(&u) || u!=0x80000000 || laser_tiny(&v) || v!=1) return 3;
    if (laser_small(&u) || u!=1 || laser_coeff(&u) || u!=0x3c23d70a) return 4;
    if (laser_shadow(1.0f,&u) || u!=0x3f800000) return 5;
    return 0;
}
"#;
    for force in [false, true] {
        let c = emit_module(
            &m,
            EmitOptions {
                force_all_checks: force,
                ..Default::default()
            },
        )
        .c_source;
        let path =
            std::env::temp_dir().join(format!("laser-float-const-{}-{force}", std::process::id()));
        compile_c_to_executable(
            &format!("{c}{driver}"),
            &path,
            if force { "-O0" } else { "-O3" },
            force,
        )
        .unwrap();
        let status = Command::new(&path).status().unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(status.success(), "{status}");
    }
}
