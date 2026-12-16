use super::{bridge, env, parse, Node, Refused};

pub(crate) fn substitutes(text: &str) -> Result<bool, Refused> {
    let mut raw = vec![0; 64];
    loop {
        match laser_style::ks_calc_owner_decision(text.as_bytes(), env::linked(), &mut raw).unwrap()
        {
            0 => return Ok(false),
            64 => return Ok(true),
            u32::MAX => raw.resize(bridge::grow(raw.len()), 0),
            code => return Err(parse::why_code(code)),
        }
    }
}

pub(super) fn expression(text: &str, bind_keyboard: bool) -> Option<Node> {
    parse::owner_tree(text, bind_keyboard)
}
