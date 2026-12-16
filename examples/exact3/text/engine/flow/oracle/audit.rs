fn audit_case(id:usize, left:&original::Items, right:&items::Items) {
    let styles=[TextStyle {white_space:Normal,..Default::default()},
                TextStyle {white_space:PreLine,..Default::default()}];
    let reference=stock::phase_one(left,&styles);
    let actual=flow::phase_one(right,&styles);
    assert_eq!(left.text(), right.text(), "audit {id}");
    assert_eq!(format!("{:?}",left.items()),format!("{:?}",right.items()),"audit {id}");
    for i in 0..=left.text().len()+1 {
        assert_eq!(left.utf16_offset(i),right.utf16_offset(i),"audit {id} byte {i}");
    }
    let twin=actual.clone();
    assert_eq!(actual,twin);
    assert_eq!(format!("{reference:?}"),format!("{twin:?}"),"mapped columns {id}");
    assert_eq!(reference.text,actual.text,"audit {id}");
    assert_eq!(reference.cells.len(),actual.cells.len());
    for (i,(x,y)) in reference.cells.iter().zip(&actual.cells).enumerate() {
        assert_eq!((x.byte(),x.ch(),reference.style(i),reference.source(i)),
                   (y.byte(),y.ch(),actual.style(i),actual.source(i)),"audit {id} at {i}");
        assert_eq!(format!("{:?}",reference.cell_kind(i)),format!("{:?}",actual.cell_kind(i)));
    }
    assert_eq!(format!("{:?}",reference.edges),format!("{:?}",actual.edges));
}

fn audit_cases(only:Option<usize>) -> usize {
    let stock=audit_cases!(original);
    let staged=audit_cases!(items);
    assert_eq!(stock.len(),staged.len());
    for (id,(a,b)) in stock.iter().zip(&staged).enumerate() {
        if only.is_none() || only==Some(id) { audit_case(id,a,b); }
    }
    stock.len()
}
