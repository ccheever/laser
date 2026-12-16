pub(crate) fn framed_candidate(
    c: &Component,
    ct: &ComponentTypes,
    classes: bool,
    feature: &mut bool,
) -> bool {
    let mut text = Vec::new();
    let mut rows = Vec::new();
    let types = ct
        .props
        .iter()
        .chain(&ct.slots)
        .chain(&ct.derives)
        .chain(ct.actions.iter().flatten());
    let facts = crate::components::checked_values(types).0;
    for (i, [_, flags]) in facts.into_iter().enumerate() {
        if i < ct.props.len() && flags & 6 != 0 {
            rows.extend([2, 0, 0, 0, 1, (flags >> 2) & 1, 0, 0]);
        }
        rows.extend([1, flags & 1, 0, 0]);
    }
    for s in &c.states {
        rows.extend([2, 0, 0, 0, 0, u32::from(c.persists(&s.name)), 0, 0]);
    }
    for a in &c.actions {
        rows.extend([2, 1, 0, 0]);
        let mut book = crate::components::Occurrences::default();
        for s in &c.states {
            book.add(s.name.as_bytes());
        }
        for e in a.effects().iter() {
            book.add(e.target.as_bytes());
        }
        for target in book.link(c.states.len(), true) {
            rows.extend([1, u32::from(target != 0), 0, 0]);
        }
        rows.extend([1, u32::from(stmts_pure_local(&a.body)), 0, 0]);
    }
    if !c.actions.is_empty() {
        rows.extend([3, u32::from(all_value_props_read(c, ct)), 0, 0]);
    }
    view_events(c, &mut text, &mut rows);
    match cl_ffi::ffi::cl_components_frames(&text, &rows, classes, true).unwrap() {
        0 => false,
        n @ (1 | 2) => {
            *feature = n == 2;
            true
        }
        _ => panic!("invalid view input"),
    }
}
