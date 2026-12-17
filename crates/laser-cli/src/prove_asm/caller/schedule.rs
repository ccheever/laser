//! @ref LLP 0049.012.008#revision — render the same typed caller
//! a second time, changing only the iterator at its one selected loop.
use super::*;
pub(super) use laser_emit_c::emit::LoopSchedule;

pub(super) fn emit<'a>(
    ex: &mut Export<'a>,
    index: usize,
    f: &'a IrFunction,
    target: &str,
    plan: &LoopSchedule,
    entry: usize,
    scope: &str,
    bindings: &mut String,
    reports: &mut Vec<String>,
) -> Result<()> {
    let m = ex.modules[index];
    let ret = shape(m, f.ret_ty)?;
    let params = binders(m, f, &f.params)?;
    let body = body::emit(ex, index, m, f, target, Some(plan))?;
    let rule = if plan.split.is_some() {
        reports.push(format!("{scope}additive"));
        "split_turn"
    } else {
        "Schedule.exact_loop"
    };
    writeln!(
        ex.script,
        "def scheduled (run : Dispatch) (fuel : Nat){params} : Option ({ret}) := do\n{body}"
    )
    .unwrap();
    let args = (0..f.params.len() + 2)
        .map(|i| format!(" x{i}"))
        .collect::<String>();
    writeln!(ex.script,
        "theorem schedule_eq : scheduled = entry{entry} := by\n  funext{args}\n  simp only [scheduled, entry{entry}, {target}, {rule}]").unwrap();
    writeln!(ex.script,
        "theorem schedule_portable : scheduled (applyBlock machine) = entry{entry} (applyBlock portable) := by\n  rw [schedule_eq, entry{entry}_equivalent]").unwrap();
    reports.push(format!("{scope}schedule_portable"));
    let width = plan.width;
    let stride = plan.stride;
    writeln!(
        ex.script,
        "theorem schedule_guard (i stop j : Nat) (h : stop < 2^32)
    (slot : j < ((stop - i) / {}) * {width}) :
    i + j * {stride} ≤ stop ∧ {stride} ≤ stop - (i + j * {stride}) ∧
    i + j * {stride} + {stride} < 2^32 :=
  Schedule.fits i stop {stride} {width} j (by decide) h slot",
        width * stride
    )
    .unwrap();
    reports.push(format!("{scope}schedule_trace"));
    reports.extend([
        format!("{scope}schedule_guard"),
        format!("{scope}schedule_eq"),
    ]);
    let partial = plan.split.map_or("null".into(), |(a, v)| {
        format!(
            r#"{{"slot":{},"term":{},"law":"{scope}additive"}}"#,
            a.0, v.0
        )
    });
    let copies = if width == 1 { 1 } else { width + 1 };
    write!(bindings,r#""schedule":{{"root":{},"ir_offset":{},"cursor":{},"end":{},"stride":{stride},"width":{width},"c_copies_per_loop_site":{copies},"partial":{partial},"provider":{},"step":"{scope}{target}_turn0","entry":"{scope}scheduled","theorem":"{scope}schedule_eq","portable":"{scope}schedule_portable","trace":"{scope}schedule_trace","guard":"{scope}schedule_guard","scope":"typed_ir","native_verified":false}},"#,
      jstr(&plan.root),plan.span,plan.cursor.0,plan.end.0,jstr(&plan.provider)).unwrap();
    Ok(())
}
