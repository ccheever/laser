// The integration tests keep their own assertions. These observers also
// call the unmodified public admission functions on every compiled plan.
use exact_core_plan as stock;
use exact_plan::{Opcode, Plan};
include!("abi/admission.rs");

fn capture(label: &str, p: &Plan, admission: &stock::Admission) {
    use std::io::Write;
    let mut n = 0u64;
    let mut checksum = 0u64;
    p.each_code(&mut |c| {
        let code = p.code(c);
        for op in [Opcode::LoadSlot, Opcode::LoadDerive, Opcode::Str] {
            let expected = stock::direct(code, op).map_or(0, |v| (1 << 32) | v as u64);
            assert_eq!(ffi::cp_direct(code, op as u8), Ok(expected));
            checksum = checksum.wrapping_mul(31).wrapping_add(expected);
            n += 1;
        }
    });
    let used = &admission.used;
    let base = ffi::cp_needs_session(
        p.regions.len() as u32,
        p.component_defs.len() as u32,
        p.component_uses.len() as u32,
        p.slots.len() as u32,
        p.resources.len() as u32,
        p.actions.len() as u32,
        p.derives.len() as u32,
        p.timers.len() as u32,
    )
    .unwrap();
    for (mode, opcodes) in [
        ((0u8), (|_: &str| false) as fn(&str) -> bool),
        (1, |_| true),
        (2, exact_core_link::DYNAMIC.opcodes),
    ] {
        let expected = stock::needs_session(p, used, opcodes);
        let actual = base
            || used.keys().any(
                |key| match ffi::cp_admission_usage(key.as_bytes()).unwrap() {
                    0 => false,
                    1 => true,
                    2 => opcodes(&key[7..]),
                    _ => unreachable!(),
                },
            );
        assert_eq!(expected, actual, "{mode}");
    }
    let fail = stock::needs_failure_records(used);
    let font = stock::sets_root_font(used);
    let words = stock::needs_property_words(p);
    assert_eq!(
        used.keys()
            .any(|k| ffi::cp_needs_failure_records(k.as_bytes()).unwrap()),
        fail
    );
    assert_eq!(
        used.keys()
            .any(|k| ffi::cp_sets_root_font(k.as_bytes()).unwrap()),
        font
    );
    assert_eq!(
        p.bindings.iter().any(|b| ffi::cp_needs_property_words(
            b.kind == exact_plan::BindingKind::Prop,
            b.id.into(),
            false
        )
        .unwrap()),
        words
    );
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var_os("ADMISSION_CASES").unwrap())
        .unwrap();
    writeln!(
        out,
        "{label}\t{}\t{}\t{}\t{}\t{n}\t{checksum}\t{base}\t{fail}\t{font}\t{words}",
        p.nodes.len(),
        used.len(),
        used.values().sum::<usize>(),
        admission.missing.len()
    )
    .unwrap();
}
fn compile_observed(label: &str, source: &str) -> Result<Plan, contract::CompileError> {
    let p = contract::compile(source)?;
    let admission = exact_core_link::admit(&p).unwrap();
    capture(label, &p, &admission);
    Ok(p)
}
fn census_observed(p: &Plan) -> Result<stock::Admission, String> {
    let admission = exact_core_link::admit(p)?;
    capture("census", p, &admission);
    Ok(admission)
}

mod census;
mod container_link;
mod fixed;
