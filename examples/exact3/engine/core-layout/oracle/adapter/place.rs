fn place(area: Area, grid_cols: u32, out: &mut BoxStyle) {
    let mut dst = [0; 5];
    assert_eq!(
        cl_abi::cl_place(
            area.row,
            area.rows,
            area.column,
            area.columns,
            grid_cols,
            &mut dst
        ),
        Ok(true)
    );
    let end = match dst[3] {
        u32::MAX => GridLine::Line(-1),
        n => GridLine::Span(n),
    };
    out.grid_item.placement = [
        [GridLine::Line(dst[2] as i32), end],
        [GridLine::Line(dst[0] as i32), GridLine::Span(dst[1])],
    ];
    if dst[4] != 0 {
        out.display = Display::None;
    }
}
