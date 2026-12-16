// A direct Arc caller like core-engine's ExactApp. Compile this as a
// library against the stock and adapted package to see the API gap.
use exact_core_plan::PlanRef;
use exact_plan::Plan;
use std::sync::Arc;

pub fn share(plan: &Arc<Plan>) -> PlanRef {
    Arc::clone(plan)
}
