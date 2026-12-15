pub(crate) fn tx_ops(plan:&Plan,code:exact_plan::Code)->Vec<u64>{
    crate::active::walk(plan,vec![code]).into_iter()
        .flat_map(|i|[i.op as u64,i.args[0]]).collect()
}
pub(crate) fn tx_body(plan:&Plan,code:exact_plan::Code)->Option<Vec<u64>>{
    Some(exact_plan::bytecode::instructions(plan.code(code)).collect::<Result<Vec<_>,_>>().ok()?
        .into_iter().flat_map(|i|[i.op as u64,i.args[0]]).collect())
}
