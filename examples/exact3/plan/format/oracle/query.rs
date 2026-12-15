pub fn cleared(plan: &Plan, empty: &Plan) {
    let ids = plan.query_params.iter().map(|r| r.name.0.to_le_bytes()).flatten().collect::<Vec<_>>();
    std::fs::write("query-ids", ids).unwrap();
    std::fs::write("query-full", plan.encode()).unwrap();
    std::fs::write("query-cleared", empty.encode()).unwrap();
}
pub fn invalid(plan: &Plan) -> Result<(), PlanError> {
    let answer = plan.validate();
    std::fs::write("invalid-plan", plan.encode()).unwrap();
    std::fs::write("invalid-error", format!("{:?}", answer.as_ref().unwrap_err())).unwrap();
    answer
}
