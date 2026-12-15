pub(crate) fn check(function: Stdlib) -> CallCheck {
    let tag = lower_abi::web_call_check(function as u8).unwrap();
    match tag {
        0 => CallCheck::Total,
        1 => CallCheck::Refuses,
        2 => CallCheck::ListWork,
        3 => CallCheck::StringExtent,
        _ => panic!("invalid standard call"),
    }
}

pub(crate) fn can_refuse(function: Stdlib) -> bool {
    lower_abi::web_call_can_refuse(function as u8).unwrap()
}
