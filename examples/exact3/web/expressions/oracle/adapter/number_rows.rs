use crate::{expr::Helper, plan::Plan};
pub(crate) fn wire(plan: &Plan, source: String, transaction: bool) -> Result<String,String> {
    let flags = Helper::Parsed.needed(plan) as u32
        | ((!plan.resources.is_empty() as u32) << 1) | ((transaction as u32) << 2);
    crate::expr_k::wire(flags, &source)
}

#[cfg(test)]
#[path = "number_rows_tests.rs"]
mod tests;
