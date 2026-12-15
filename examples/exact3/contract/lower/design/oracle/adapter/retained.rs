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
    fn packet(views: &std::collections::BTreeMap<String, crate::DeclaredView>) -> Vec<u8> {
        fn count(buf: &mut Vec<u8>, n: usize) {
            buf.extend(u32::try_from(n).unwrap().to_le_bytes());
        }
        fn text(buf: &mut Vec<u8>, s: &str) {
            count(buf, s.len());
            buf.extend(s.as_bytes());
        }
        let mut bytes = Vec::new();
        for (name, v) in views {
            text(&mut bytes, name);
            text(&mut bytes, &v.extension);
            count(&mut bytes, v.props.len());
            for (key, value) in &v.props {
                text(&mut bytes, key);
                text(&mut bytes, value);
            }
            count(&mut bytes, v.required.len());
            for key in &v.required {
                text(&mut bytes, key);
            }
            count(&mut bytes, v.events.len());
            for (key, args) in &v.events {
                text(&mut bytes, key);
                count(&mut bytes, args.len());
                for arg in args {
                    text(&mut bytes, arg);
                }
            }
        }
        bytes
    }
    let keys = cx.design_scan.as_ref().map(|s| {
        [
            u32::from(s.declared != *declared),
            u32::from(
                !s.views
                    .values()
                    .map(|v| &v.defaults)
                    .eq(views.values().map(|v| &v.defaults)),
            ),
            u32::from(s.carried_rows != carried_rows),
            1,
            1,
        ]
    });
    let prior = cx
        .design_scan
        .as_ref()
        .map_or_else(Vec::new, |s| packet(&s.views));
    let mut capture = [0; 3];
    let action = crate::ffi::cl_theme_retained_job(
        cx.stops_at_refusal(),
        keys.as_ref().map_or(&[], |x| &x[..]),
        &prior,
        &packet(&views),
        &mut capture,
    )
    .unwrap();
    assert_ne!(action, u32::MAX);
    let offer = cx.design_scan.take();
    let scan = if capture[0] == 1 {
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
    if capture[1] != 0 {
        cx.rows = scan.rows.clone();
    }
    if capture[2] != 0 {
        cx.left = scan.read.left.clone();
    }
    let said = scan.read.bind(design);
    cx.design_scan = Some(scan);
    said
}
