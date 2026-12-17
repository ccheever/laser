//! @ref LLP 0049.012.003#automatic-comparison-trial — equality of
//! two optional results for all common inputs and per-loop bounds.
use super::{BTreeMap, BTreeSet, Model, Result, Side, Ty, jstr, observation, reductions};
use std::fmt::Write;

pub(super) struct Root {
    pub entry: String,
    pub body: String,
    pub fold_packet: Option<(usize, String)>,
    pub scheduled: bool,
    pub side: Side,
    pub alias: Option<String>,
    pub inputs: Vec<Ty>,
    pub result: Ty,
    pub observations: observation::Leaves,
    pub reductions: reductions::Leaves,
    pub definitions: BTreeSet<String>,
}

pub(super) fn emit(
    model: &mut Model,
    roots: &BTreeMap<String, Root>,
    pairs: &str,
    side: Side,
) -> Result<()> {
    model.script.push_str(include_str!("equality.lean"));
    let mut remaining = roots
        .iter()
        .filter_map(|(n, r)| (r.side == Side::Live).then_some(n.as_str()))
        .collect::<BTreeSet<_>>();
    let mut seen = BTreeSet::new();
    let mut proofs = reductions::Proofs::default();
    let mut observations = observation::Proofs::default();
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
        if side == Side::Live && (y.side != Side::Frozen || !remaining.remove(left)) {
            return Err(format!(
                "--require-model-eq expects each live caller once against a ref.module.function: {pair}"
            ));
        }
        if left == right || !seen.insert((left.min(right), left.max(right))) {
            return Err(format!(
                "--require-model-eq needs distinct callers and pairs: {pair}"
            ));
        }
        if !matches!(x.result, Ty::Scalar(_)) || x.result != y.result || x.inputs != y.inputs {
            return Err(format!(
                "--require-model-eq needs identical input types and scalar result: {pair}"
            ));
        }
        // Only unfold ordinary equations reachable from this pair.
        let mut defs = x
            .definitions
            .union(&y.definitions)
            .map(|d| format!("{d}.eq_unfold,"))
            .collect::<String>();
        let tests = observations.emit(model, &x.observations, &y.observations);
        // Bind reassociation otherwise puts arbitrary work between a
        // branch and the tested result. First try the observation where
        // the conditional is still the immediate continuation.
        let ordinary = defs.clone();
        proofs.emit(model, &x.reductions, &y.reductions, &mut defs);
        let (before, finish) = if tests.is_empty() {
            (String::new(), "rfl")
        } else {
            let before = include_str!("observer.lean.in")
                .trim_end()
                .replace("@ORDINARY@", &ordinary)
                .replace("@OBSERVATIONS@", &tests);
            // Preserve partial rewrites when the ordinary simplifier
            // still has work to do. A reduction or prefix check may
            // also expose a new test in the second pass.
            defs.push_str(&tests);
            defs.push_str("ne_eq, zero_left, ite_not,");
            (
                before,
                r#"first | (with_reducible rfl) | fail "@NAME@: exact caller equality unresolved after zero test""#,
            )
        };
        let args = (0..=x.inputs.len())
            .map(|j| format!(" arg{j}"))
            .collect::<String>();
        let name = format!("model_eq{i}");
        let proof = include_str!("comparison.lean.in")
            .replace("@BEFORE@", &before)
            .replace("@FINISH@", finish)
            .replace("@NAME@", &name)
            .replace("@L@", &x.entry)
            .replace("@R@", &y.entry)
            .replace("@ARGS@", &args)
            .replace("@DEFS@", &defs);
        model.script.push_str(&proof);
        let public = if let (Some(a), Some(b)) = (&x.alias, &y.alias) {
            writeln!(model.script, "theorem {a}.agrees : {a} = {b} := {name}").unwrap();
            // @ref LLP 0049.012.008#revision — make the selected
            // computation usable wherever the original result was proved.
            let mut fields = format!(r#","rewrite":"{a}.agrees""#);
            if x.scheduled {
                let lemma = format!("{a}.scheduled_agrees");
                writeln!(model.script,
                    "theorem {lemma} : Live.scheduled (applyBlock machine) = {b} := by\n  rw [Live.schedule_eq]\n  exact {name}").unwrap();
                write!(fields, r#","scheduled_rewrite":"{lemma}""#).unwrap();
                model.reports.push(lemma);
            }
            fields
        } else {
            String::new()
        };
        receipts.push(format!(
            r#"{{"left":{},"right":{},"theorem":"{name}","scope":"typed_ir","result":"option","fuel":"per_loop","includes_preconditions":true,"success_proved":false{public}}}"#,
            jstr(left), jstr(right)
        ));
        model.reports.push(name);
    }
    if let Some(name) = remaining.first() {
        return Err(format!("--require-model-eq missing live caller {name}"));
    }
    observations.record(model);
    proofs.record(model);
    write!(
        model.bindings,
        r#""model_equalities":[{}],"#,
        receipts.join(",")
    )
    .unwrap();
    Ok(())
}
