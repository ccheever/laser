fn driver(p: &Plan, flex: bool, grid: bool, buttons: bool, tier2: bool) -> &'static str {
    let layout = exact_core_plan::needs_layout(p);
    let columns = exact_core_plan::flex_columns(p);
    let mut buf = [0; 128];
    let n =
        crate::bridge::ffi::cl_layout_link(layout, flex, grid, columns, buttons, tier2, &mut buf)
            .unwrap();
    match std::str::from_utf8(&buf[..n as usize]).unwrap() {
        "None" => "None",
        "Some(exact_core_layout::driver_all_tier2)" => "Some(exact_core_layout::driver_all_tier2)",
        "Some(exact_core_layout::driver_all_without_inline)" => {
            "Some(exact_core_layout::driver_all_without_inline)"
        }
        "Some(exact_core_layout::driver_block_buttons_tier2)" => {
            "Some(exact_core_layout::driver_block_buttons_tier2)"
        }
        "Some(exact_core_layout::driver_block_buttons_without_inline)" => {
            "Some(exact_core_layout::driver_block_buttons_without_inline)"
        }
        "Some(exact_core_layout::driver_block_tier2)" => {
            "Some(exact_core_layout::driver_block_tier2)"
        }
        "Some(exact_core_layout::driver_block_without_inline)" => {
            "Some(exact_core_layout::driver_block_without_inline)"
        }
        "Some(exact_core_layout::driver_flex_buttons_tier2)" => {
            "Some(exact_core_layout::driver_flex_buttons_tier2)"
        }
        "Some(exact_core_layout::driver_flex_buttons_without_inline)" => {
            "Some(exact_core_layout::driver_flex_buttons_without_inline)"
        }
        "Some(exact_core_layout::driver_flex_tier2)" => {
            "Some(exact_core_layout::driver_flex_tier2)"
        }
        "Some(exact_core_layout::driver_flex_without_inline)" => {
            "Some(exact_core_layout::driver_flex_without_inline)"
        }
        "Some(exact_core_layout::driver_grid_buttons_tier2)" => {
            "Some(exact_core_layout::driver_grid_buttons_tier2)"
        }
        "Some(exact_core_layout::driver_grid_buttons_without_inline)" => {
            "Some(exact_core_layout::driver_grid_buttons_without_inline)"
        }
        "Some(exact_core_layout::driver_grid_flex_tier2)" => {
            "Some(exact_core_layout::driver_grid_flex_tier2)"
        }
        "Some(exact_core_layout::driver_grid_flex_without_inline)" => {
            "Some(exact_core_layout::driver_grid_flex_without_inline)"
        }
        "Some(exact_core_layout::driver_grid_rows_buttons_tier2)" => {
            "Some(exact_core_layout::driver_grid_rows_buttons_tier2)"
        }
        "Some(exact_core_layout::driver_grid_rows_buttons_without_inline)" => {
            "Some(exact_core_layout::driver_grid_rows_buttons_without_inline)"
        }
        "Some(exact_core_layout::driver_grid_rows_tier2)" => {
            "Some(exact_core_layout::driver_grid_rows_tier2)"
        }
        "Some(exact_core_layout::driver_grid_rows_without_inline)" => {
            "Some(exact_core_layout::driver_grid_rows_without_inline)"
        }
        "Some(exact_core_layout::driver_grid_tier2)" => {
            "Some(exact_core_layout::driver_grid_tier2)"
        }
        "Some(exact_core_layout::driver_grid_without_inline)" => {
            "Some(exact_core_layout::driver_grid_without_inline)"
        }
        "Some(exact_core_layout::driver_rows_buttons_tier2)" => {
            "Some(exact_core_layout::driver_rows_buttons_tier2)"
        }
        "Some(exact_core_layout::driver_rows_buttons_without_inline)" => {
            "Some(exact_core_layout::driver_rows_buttons_without_inline)"
        }
        "Some(exact_core_layout::driver_rows_tier2)" => {
            "Some(exact_core_layout::driver_rows_tier2)"
        }
        "Some(exact_core_layout::driver_rows_without_inline)" => {
            "Some(exact_core_layout::driver_rows_without_inline)"
        }
        _ => panic!("unrecognized layout literal"),
    }
}
