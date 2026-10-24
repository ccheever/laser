//! @ref LLP 0007#build-8-streaming-input--2026-10-24 — aggregate moves retain a checked resource sentinel
use crate::ir::{Program, Ty};

pub(super) fn live(program: &Program, t: &Ty, p: &str) -> String {
    match t {
        Ty::ReadFile => format!("(void)lsr_file_live(&({p}));\n"),
        Ty::Option(t) => format!(
            "if (({p}).tag == 1) {{ {} }}\n",
            live(program, t, &format!("({p}).u.v1.f0"))
        ),
        Ty::Result(t, e) => format!(
            "if (({p}).tag == 0) {{ {} }} else {{ {} }}\n",
            live(program, t, &format!("({p}).u.v0.f0")),
            live(program, e, &format!("({p}).u.v1.f0"))
        ),
        Ty::Enum(i) if program.has_resource(t) => format!(
            "if (({p}).tag == {}) lsr_trap(\"E_USE_AFTER_MOVE\", \"value has moved\");\n",
            program.enums[*i].variants.len()
        ),
        Ty::Record(_) => program
            .field_tys(t)
            .iter()
            .enumerate()
            .map(|(i, t)| live(program, t, &format!("({p}).f{i}")))
            .collect(),
        Ty::Tuple(ts) => ts
            .iter()
            .enumerate()
            .map(|(i, t)| live(program, t, &format!("({p}).f{i}")))
            .collect(),
        _ => String::new(),
    }
}
// The containing value was zeroed. Choose a variant containing a NULL file,
// even if the value we moved was originally None or Err.
pub(super) fn moved(program: &Program, t: &Ty, p: &str) -> String {
    match t {
        Ty::Option(t) if program.has_resource(t) => {
            format!(
                "({p}).tag = 1; {}",
                moved(program, t, &format!("({p}).u.v1.f0"))
            )
        }
        Ty::Result(t, _) if program.has_resource(t) => moved(program, t, &format!("({p}).u.v0.f0")),
        Ty::Result(_, e) if program.has_resource(e) => {
            format!(
                "({p}).tag = 1; {}",
                moved(program, e, &format!("({p}).u.v1.f0"))
            )
        }
        Ty::Enum(i) if program.has_resource(t) => {
            format!("({p}).tag = {};\n", program.enums[*i].variants.len())
        }
        Ty::Record(_) => program
            .field_tys(t)
            .iter()
            .enumerate()
            .map(|(i, t)| moved(program, t, &format!("({p}).f{i}")))
            .collect(),
        Ty::Tuple(ts) => ts
            .iter()
            .enumerate()
            .map(|(i, t)| moved(program, t, &format!("({p}).f{i}")))
            .collect(),
        _ => String::new(),
    }
}
