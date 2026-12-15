// The private harvest module wraps only the callee names in copies of
// the two test modules. Integration uses both original modules verbatim.
use crate::{observe, oracle::Oracle};

thread_local! {
    static REASONS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    static STEPS: std::cell::RefCell<Vec<Vec<String>>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn refusal_class(reason: &str) -> &'static str {
    REASONS.with_borrow_mut(|v| v.push(reason.into()));
    crate::refusal_class(reason)
}

#[derive(Default)]
struct Census(crate::census::Census);

impl std::ops::Deref for Census {
    type Target = crate::census::Census;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Census {
    fn observe(&mut self, step: &[String]) -> Vec<crate::census::Finding> {
        STEPS.with_borrow_mut(|v| v.push(step.to_vec()));
        self.0.observe(step)
    }
}

pub fn inputs() -> (Vec<String>, Vec<Vec<String>>) {
    census_cases::capture();
    wrong_types_fail_and_nonfinite_boundaries_are_values();
    curried_failures_keep_the_inner_class_and_omitted_commits_are_counted();
    (REASONS.take(), STEPS.take())
}
