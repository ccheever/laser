// Appended to the scratch table module to read the private Area fields.
pub fn group(src: &[u32]) -> Vec<u32> {
    use exact_core::layout_seam::LayoutDriver;
    let mut driver = crate::inspectable_driver();
    driver.begin();
    let table = SlotId::initial(1);
    let style = ComputedStyle::default();
    assert!(driver
        .mount(table, None, LayoutKind::Table, &style, "", None)
        .unwrap());
    let mut cells = src[1..].chunks_exact(3).peekable();
    for i in 0..src[0] {
        let row = SlotId::initial(i + 2);
        assert!(driver
            .mount(row, Some(table), LayoutKind::TableRow, &style, "", None)
            .unwrap());
        while cells.peek().is_some_and(|cell| cell[0] == i) {
            let cell = cells.next().unwrap();
            let id = SlotId::initial(src[0] + 2 + cells.len() as u32);
            assert!(driver
                .mount(id, Some(row), LayoutKind::TableCell, &style, "", None)
                .unwrap());
            driver.table_set_span(id, false, Some(cell[1]));
            driver.table_set_span(id, true, Some(cell[2]));
        }
    }
    assert!(cells.next().is_none());
    let (f, items) = driver.form_grid(table, &driver.dom_children_of(table), Some(Context::Table));
    let mut dst = vec![f.columns];
    for item in items {
        if driver.part_of(item.slot) == Some(Part::Cell) {
            dst.extend([item.area.column, item.area.rows]);
        }
    }
    assert_eq!(dst.len(), 1 + 2 * (src.len() / 3));
    while driver.rollback().is_none() {}
    dst
}

pub fn placement(s: &[u32]) -> Vec<u32> {
    let area = Area {
        row: s[0],
        rows: s[1],
        column: s[2],
        columns: s[3],
    };
    let mut style = BoxStyle::default();
    place(area, s[4], &mut style);
    let [col, row] = style.grid_item.placement;
    let line = |v: &GridLine| match v {
        GridLine::Line(x) => *x as u32,
        GridLine::Span(n) => *n,
        _ => unreachable!(),
    };
    vec![
        line(&row[0]),
        line(&row[1]),
        line(&col[0]),
        line(&col[1]),
        u32::from(style.display == Display::None),
    ]
}

// Construct the DOM in the unmodified driver and observe its private
// form_grid result. Each word gives a top-level kind and a row count.
pub fn section_order(input: &[u32]) -> Vec<u32> {
    use exact_core::layout_seam::LayoutDriver;
    let mut driver = crate::inspectable_driver();
    driver.begin();
    let style=ComputedStyle::default();
    let table=SlotId::initial(1);
    assert!(driver.mount(table,None,LayoutKind::Table,&style,"",None).unwrap());
    let mut slot=2;
    let mut direct=Vec::new();
    for &word in input {
        let id=SlotId::initial(slot);
        direct.push(id);
        slot+=1;
        let kind=LayoutKind::ALL[(word&255) as usize];
        assert!(driver.mount(id,Some(table),kind,&style,"",None).unwrap());
        for _ in 0..(word>>8) {
            let row=SlotId::initial(slot);
            slot+=1;
            assert!(driver.mount(row,Some(id),LayoutKind::TableRow,&style,"",None).unwrap());
        }
    }
    let (_, items)=driver.form_grid(table,&direct,Some(Context::Table));
    let result=items.into_iter().flat_map(|v|[v.slot.slot,v.area.row,v.area.rows]).collect();
    while driver.rollback().is_none() {}
    result
}

pub fn context_sample() -> Vec<u32> {
    use exact_core::layout_seam::LayoutDriver;
    let mut d=crate::inspectable_driver();
    d.begin();
    let id=SlotId::initial(42);
    assert!(d.mount(id,None,LayoutKind::Table,&ComputedStyle::default(),"",None).unwrap());
    let mut v=vec![u32::from(d.table_context(id)==Some(Context::Table))];
    for kind in LayoutKind::ALL {
        v.push(Part::of(kind).map_or(0,|p|1+p as u32));
    }
    while d.rollback().is_none() {}
    v
}
