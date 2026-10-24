//! [inferred] Draft runtime checks are evidence, never a termination proof.
//! @ref LLP 0002.000#p3-the-specification-is-what-humans-already-review-it-is-short-and-it-can-say-what-a-proof-needs
use super::{EvalResult, Evaluator};
use crate::{fault::Trap, value::Value};
use laser_syntax::ast::{Expr, LoopSpec};

impl Evaluator<'_> {
    pub(super) fn invariants(&mut self, spec: &LoopSpec) -> EvalResult {
        for expr in &spec.invariants {
            self.predicate(expr, "E_INVARIANT_FAILED", "invariant failed".into())?;
        }
        Ok(Value::Unit)
    }
    pub(super) fn measure(
        &mut self,
        expr: &Expr,
        previous: Option<i128>,
    ) -> Result<i128, super::Flow> {
        let message = match previous {
            Some(n) => {
                format!("decreases failed (previous measure {n}; expected 0 <= current < previous)")
            }
            None => "decreases failed (expected a nonnegative integer)".into(),
        };
        let value = self.checked_observation(expr, "E_DECREASES_FAILED", message, |v| {
            let Value::Int { value, .. } = v else {
                return Err(Trap::type_error("integer measure"));
            };
            Ok(*value >= 0 && previous.is_none_or(|n| *value < n))
        })?;
        let Value::Int { value, .. } = value else {
            unreachable!()
        };
        Ok(value)
    }
}
