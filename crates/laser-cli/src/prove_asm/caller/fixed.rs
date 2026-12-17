//! @ref LLP 0049.012.005#revision — specialize the existing
//! equations. The same value must work even at zero fuel.
use super::{BTreeMap, Model, Result, Side, VIEW, WORD, compare, jstr};
use crate::prove_asm::fixed_view::View;
use std::fmt::Write;

pub(super) fn emit(
    model: &mut Model,
    roots: &BTreeMap<String, compare::Root>,
    views: &[View<'_>],
) -> Result<()> {
    if views.is_empty() {
        return Ok(());
    }
    model.script.push_str(include_str!("fixed.lean"));
    let mut receipts = vec![];
    for view in views {
        let root = roots
            .get(view.root)
            .filter(|r| r.side != Side::Frozen && r.inputs == [VIEW] && r.result == WORD)
            .ok_or("expected live fixed view root")?;
        let defs = root
            .definitions
            .iter()
            .map(|d| format!("{d}.eq_unfold,"))
            .collect::<String>();
        let name = view.theorem();
        let width = view.width;
        // Empty cases, one symbolic word per element and a non-empty
        // tail. The length premise must rule out every other case.
        let shape = (0..width).rev().fold("_ | ⟨_, _⟩".to_string(), |tail, i| {
            format!("_ | ⟨w{i}, {tail}⟩")
        });
        model.script.push_str(
            &include_str!("fixed.lean.in")
                .replace("@ENTRY@", &root.entry)
                .replace("@FIXED@", &name)
                .replace("@N@", &width.to_string())
                .replace("@DEFS@", &defs)
                .replace("@SHAPE@", &shape),
        );
        model.reports.push(format!("{name}.total"));
        model.reports.push(format!("{name}.consume"));
        receipts.push(format!(
            r#"{{"root":{},"words":{width},"entry":"{}","result":"{name}.result","total":"{name}.total","consume":"{name}.consume","fuel":"all","scope":"typed_ir"}}"#,
            jstr(view.root), root.entry
        ));
    }
    write!(model.bindings, r#""fixed_views":[{}],"#, receipts.join(",")).unwrap();
    Ok(())
}
