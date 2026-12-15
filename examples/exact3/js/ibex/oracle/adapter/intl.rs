fn parse_style_length() {
    match crate::k::ibx_style(s.as_bytes()).unwrap() {
        1 => Ok(StyleLength::Full),
        2 => Ok(StyleLength::Long),
        3 => Ok(StyleLength::Medium),
        4 => Ok(StyleLength::Short),
        _ => Err(vm.make_range_error(&format!("unsupported Intl style: {s}"))),
    }
}
