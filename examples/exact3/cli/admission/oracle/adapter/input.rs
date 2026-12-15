fn check_input(request: &Request) -> (usize, String) {
    let alias = request.string("stdin-as");
    let target = request.target.as_deref();
    let host = request.host.unwrap_or_default();
    let flags = [
        request.flag("overlays-stdin"),
        request.flag("stdin"),
        request.flag("grammar-textmate"),
        request.flag("grammar-treesitter"),
        alias.is_some(),
        target.is_some(),
    ]
    .map(u32::from);
    let target = target.unwrap_or_default().as_bytes();
    let alias = alias.unwrap_or_default().as_bytes();
    let mut dst = vec![0; 128 + target.len() + alias.len()];
    let n = crate::bridge::library::xcli_check(host.as_bytes(), target, alias, &flags, &mut dst)
        .unwrap();
    let mut r = crate::parse::Reader(&dst[..usize::try_from(n).unwrap()]);
    let mode = r.num();
    (
        mode,
        if r.0.is_empty() {
            String::new()
        } else {
            r.text()
        },
    )
}

fn diag_id_for(error: &contract::CompileError) -> Id {
    match crate::bridge::library::xcli_check_id(error.id.as_bytes(), error.is_warning()).unwrap() {
        0 => ids::CHECK_FINDING,
        1 => ids::LOWER_TERMINATION_BOUND,
        2 => ids::CHECK_WARNING,
        3 => ids::ANALYZE_READ_AFTER_ASSIGN,
        4 => ids::LOWER_CONTROL_UNNAMED,
        5 => ids::LOWER_CONTROL_IMAGE_UNNAMED,
        6 => ids::LOWER_PRESS_NOT_CONTROL,
        _ => unreachable!(),
    }
}
