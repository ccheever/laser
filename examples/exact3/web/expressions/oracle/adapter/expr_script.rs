use super::Checked;
use crate::{expr_k as k, plan::Plan};

pub(crate) fn finite_helper(plan:&Plan) -> &'static str {
    static TEXT: [std::sync::OnceLock<String>;2] = [const {std::sync::OnceLock::new()};2];
    let enabled=plan.facts.expr_finite.get();
    let s=k::write(|buf| k::web_expr_finite_helper(enabled,buf).unwrap()).unwrap();
    TEXT[enabled as usize].get_or_init(||s)
}

pub(crate) const SCRIPT_START:&str=include_str!("script_start.txt");

pub(crate) fn script(plan:&Plan, script:String, has_equality:bool, encodes:bool,
    census:&crate::census::Census) -> Checked<String> {
    let head=crate::head::helper(plan,census);
    let helpers=plan.facts.expr_helpers.get().definitions(plan.facts.development,has_equality)?;
    let encoder=crate::routes::encoder(plan,encodes);
    Ok(k::write(|buf| k::web_expr_script(script.as_bytes(),head.as_bytes(),helpers.as_bytes(),
        encoder.as_bytes(),buf).unwrap()).unwrap())
}
