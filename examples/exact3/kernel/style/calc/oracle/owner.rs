use super::{parse, Node, Refused};
use laser_style as k;
pub(crate) fn substitutes(text: &str) -> Result<bool, Refused> {
    let found = parse::substitutes(text)?;
    let next = k::ks_calc_substitutes(found, false, false).unwrap();
    Ok(match next {
        2 => k::ks_calc_substitutes(found, true, expression(text, true).is_some()).unwrap() == 1,
        _ => next == 1,
    })
}
pub(super) fn expression(text: &str, bind_keyboard: bool) -> Option<Node> {
    if !k::ks_calc_owner(text.as_bytes(), parse::names_math(text)).unwrap() {
        return None;
    }
    parse::owner_tree(text, bind_keyboard)
}
