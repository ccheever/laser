pub(super) fn scan(
    cx: &mut LowerCx,
    file: &File,
    root: &Component,
    design: &exact_forma::Design,
    declared: &Arc<rows::Declared>,
    typing: impl FnOnce() -> rows::Typing,
    declaration_arms: &HashSet<(u32, u8)>,
    carried_rows: &[Attr],
) -> Said {
    let request = crate::ffi::cl_theme_retained_scan(
        cx.keep_design_scan,
        cx.stops_at_refusal(),
        0,
        0,
        0,
        &[],
    )
    .unwrap();
    if request == 0 {
        return Read::of_lite(file, root).bind(design);
    }
    let typing = typing();
    let views = crate::native_typed::declarations(cx);
    let keys = cx.design_scan.as_ref().map(|s| {
        [
            u32::from(s.declared != *declared),
            u32::from(s.views != views),
            u32::from(s.carried_rows != carried_rows),
            0,
            0,
        ]
    });
    let action = crate::ffi::cl_theme_retained_scan(
        cx.keep_design_scan,
        cx.stops_at_refusal(),
        0,
        0,
        0,
        keys.as_ref().map_or(&[], |x| &x[..]),
    )
    .unwrap();
    assert_ne!(action, u32::MAX);
    let offer = cx.design_scan.take();
    let scan = if action & 2 != 0 {
        offer.unwrap()
    } else {
        let mut read = Read::of(cx, file, root, declared, &typing, declaration_arms);
        let rows = rows::grouped(std::mem::take(&mut read.rows));
        DesignScan {
            declared: declared.clone(),
            views,
            carried_rows: carried_rows.to_vec(),
            read,
            rows,
        }
    };
    if action & 8 != 0 {
        cx.rows = scan.rows.clone();
        cx.left = scan.read.left.clone();
    }
    let said = scan.read.bind(design);
    cx.design_scan = Some(scan);
    said
}
