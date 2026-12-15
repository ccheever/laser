use super::*;
pub(super) const POPOVER_ERR: &str =
    "UIKit requires an alert dialog, navigation bar menu or link menu for this popover";
pub(super) fn context_id(props: &Properties) -> Option<Text> {
    let columns = props.carried()?;
    let Value::Str(s) = columns.get(PropId::ContextPopover as u16)? else {
        return None;
    };
    s.with_str(|t| ce_native_abi::ce_native_has_context(t.as_bytes()).unwrap())
        .then(|| s.clone())
}
