//! @ref LLP 0049.012.003#automatic-comparison-trial — equality of
//! two optional results for all common inputs and per-loop bounds.
use super::{BTreeMap, BTreeSet, Export, IrFunction, Result, Ty, jstr};

pub(super) struct Root<'a> {
    pub index: usize,
    pub function: &'a IrFunction,
    pub definitions: BTreeSet<String>,
}

fn inputs(f: &IrFunction) -> impl Iterator<Item = Ty> + '_ {
    f.params.iter().map(|id| f.locals[id.0 as usize].ty)
}

pub(super) fn emit(
    ex: &mut Export<'_>,
    roots: &BTreeMap<&str, Root<'_>>,
    pairs: &str,
    reports: &mut Vec<String>,
) -> Result<String> {
    ex.script.push_str(include_str!("equality.lean"));
    let mut seen = BTreeSet::new();
    let mut receipts = Vec::new();
    for (i, pair) in pairs.split(',').enumerate() {
        let (left, right) = pair
            .split_once('=')
            .ok_or("--require-model-eq expects A=B")?;
        let (Some(x), Some(y)) = (roots.get(left), roots.get(right)) else {
            return Err(format!(
                "--require-model-eq needs two emitted callers: {pair}"
            ));
        };
        let (l, r) = (x.index, y.index);
        let (a, b) = (x.function, y.function);
        if l == r || !seen.insert((l.min(r), l.max(r))) {
            return Err(format!(
                "--require-model-eq needs distinct callers and pairs: {pair}"
            ));
        }
        if !matches!(a.ret_ty, Ty::Scalar(_)) || a.ret_ty != b.ret_ty || !inputs(a).eq(inputs(b)) {
            return Err(format!(
                "--require-model-eq needs identical input types and scalar result: {pair}"
            ));
        }
        // Only unfold ordinary equations reachable from this pair.
        let defs = x
            .definitions
            .union(&y.definitions)
            .map(|d| format!("{d}.eq_unfold,"))
            .collect::<String>();
        let args = (0..=a.params.len())
            .map(|j| format!(" arg{j}"))
            .collect::<String>();
        let name = format!("model_eq{i}");
        let proof = include_str!("comparison.lean.in")
            .replace("@NAME@", &name)
            .replace("@L@", &l.to_string())
            .replace("@R@", &r.to_string())
            .replace("@ARGS@", &args)
            .replace("@DEFS@", &defs);
        ex.script.push_str(&proof);
        receipts.push(format!(
            r#"{{"left":{},"right":{},"theorem":"{name}","scope":"typed_ir","result":"option","fuel":"per_loop","includes_preconditions":true,"success_proved":false}}"#,
            jstr(left), jstr(right)
        ));
        reports.push(name);
    }
    Ok(format!(r#""model_equalities":[{}],"#, receipts.join(",")))
}
