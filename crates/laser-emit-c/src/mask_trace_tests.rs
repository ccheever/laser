//! @ref LLP 0038.001#opaque-results — both a nested trap and the value
//! after it affect the next checked operation. Preserve both during replay.
use laser_pilot::{ExecOutcome, PilotState, PilotTraceFnSpec, PilotTraceSchedule, PilotTrap, Val};
use std::{fs, process::Command};

#[test]
fn opaque_result_after_checked_operand() {
    let src = r#"
pub fn inside(in x: u32) -> u32 {
    return ~(x + 1)
}
pub fn outside(in x: u32) -> u32 {
    return (~(x + 1)) + 2
}
pub fn signed(in x: u32) -> i32 {
    return sext_i8_i32(x + 1)
}
pub fn mixed(in x: u32) -> u32 {
    return (~(x + 1)) ^ (~(x + 2))
}
"#;
    let mut module = laser_ir::elaborate_source("complement", src);
    assert!(!module.has_errors(), "{:?}", module.diagnostics);
    laser_verify::verify_module(&mut module);
    let (witness, sites) = laser_verify::build_module_lsrw(&module, "ir", "spec");
    assert_eq!(sites, 6);
    let schedule: PilotTraceSchedule = laser_verify::build_module_trace_schedules(&module)
        .into_iter()
        .map(|(id, s)| {
            (
                id,
                PilotTraceFnSpec {
                    tracked_locals: s.tracked_locals,
                    tracked_lens: s.tracked_lens,
                },
            )
        })
        .collect();
    let mut pilot = PilotState::new(&module, 10_000);
    let dir = std::env::temp_dir().join(format!("mask-replay-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("mask.lsrw"), &witness).unwrap();
    let mut batch = String::new();
    let mut expected = String::new();
    for (i, (name, arg, value, trace)) in [
        ("inside", 0, Some(4294967294), "I 4294967294"),
        ("inside", 4294967295, None, ""),
        ("outside", 0, None, "I 4294967294"),
        ("outside", 1, Some(4294967295), "I 4294967293"),
        ("outside", 4294967295, None, ""),
        ("signed", 127, Some(-128), "I -128"),
        ("signed", 4294967295, None, ""),
        ("mixed", 0, Some(3), "I 4294967294\nI 4294967293"),
        ("mixed", 4294967294, None, "I 0"),
    ]
    .into_iter()
    .enumerate()
    {
        let id = module
            .functions
            .iter()
            .find(|f| f.name == name)
            .unwrap()
            .id
            .0;
        let (out, actual, site) =
            pilot.eval_fn_with_schedule(name, &mut [Val::Int(arg)], schedule.clone());
        assert_eq!(actual, trace, "{name}({arg})");
        fs::write(dir.join(format!("{i}.trace")), actual).unwrap();
        batch.push_str(&format!("{id} {i}.trace {arg}\n"));
        if let Some(n) = value {
            assert_eq!(out, ExecOutcome::Return(Val::Int(n)));
            expected.push_str(&format!("OK {n}\n"));
        } else {
            assert!(matches!(out, ExecOutcome::Trap(PilotTrap::Overflow { .. })));
            expected.push_str(&format!("TRAP overflow {}\n", site.unwrap()));
        }
    }
    if let Some(bin) = laser_verify::find_lean_check_bin() {
        fs::write(dir.join("batch"), batch).unwrap();
        let run = Command::new(bin)
            .current_dir(&dir)
            .args(["mask.lsrw", "--eval-trace-batch", "batch"])
            .output()
            .unwrap();
        assert!(run.status.success(), "{run:?}");
        assert_eq!(String::from_utf8(run.stdout).unwrap(), expected);
    }
    fs::remove_dir_all(dir).unwrap();
    // Keep a structural check even when the external checker is absent.
    assert_eq!(witness.matches("(bin _ bor (bin _ band ").count(), 5);
}
