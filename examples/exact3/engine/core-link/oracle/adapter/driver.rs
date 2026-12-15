fn driver(p: &Plan, flex: bool, grid: bool, buttons: bool, tier2: bool) -> &'static str {
    use std::sync::OnceLock;
    // Rust promises a static return. Intern only the finite set of K paths.
    static PATHS: [OnceLock<String>; 64] = [const { OnceLock::new() }; 64];
    let layout = exact_core_plan::needs_layout(p);
    let columns = exact_core_plan::flex_columns(p);
    let mut buf = [0; 128];
    let n =
        crate::bridge::ffi::cl_layout_link(layout, flex, grid, columns, buttons, tier2, &mut buf)
            .unwrap();
    let id = [layout, flex, grid, columns, buttons, tier2]
        .iter()
        .fold(0, |i, &b| 2 * i + usize::from(b));
    let word = std::str::from_utf8(&buf[..n as usize]).unwrap();
    let interned = PATHS[id].get_or_init(|| word.to_owned());
    assert_eq!(word, interned);
    interned
}
