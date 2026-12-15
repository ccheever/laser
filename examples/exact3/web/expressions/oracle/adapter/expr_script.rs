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
    let mut mask=0;
    for h in super::Helper::ALL {
        mask |= u32::from(h.needed(plan)) << (h as u32);
    }
    let helpers=k::write(|dst|k::web_lower_definitions(mask,plan.facts.development,has_equality,dst).unwrap()).unwrap();
    let encoder=crate::routes::encoder(plan,encodes);
    Ok(k::write(|buf| k::web_expr_script(script.as_bytes(),head.as_bytes(),helpers.as_bytes(),
        encoder.as_bytes(),buf).unwrap()).unwrap())
}
