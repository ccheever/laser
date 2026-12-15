// Force definite starts behind, at and ahead of the cursor. Include
// repeated hidden items and spans ending at and crossing the last line.
pub fn sparse_cases() {
    for n in 1..=8 {
        let mut t = SimpleTree::default();
        let root=t.insert(None,source(vec![length(24.);n],vec![]));
        for i in 0..32 {
            let mut s=BoxStyle {display:Display::Block,..Default::default()};
            let start=(i*5)%n;
            if i%7==5 {s.display=Display::None;}
            s.grid_item.placement[0]=match i%4 {
                0 => [GridLine::Line(1+start as i32),GridLine::Auto],
                1 => [GridLine::Auto,GridLine::Span((1+start) as u32)],
                2 => [GridLine::Line(1),GridLine::Span(n as u32)],
                _ => [GridLine::Auto;2]
            };
            t.insert(Some(root),s);
        }
        let mut r=registry();
        exact_layout_block::register_block(&mut r);
        let mut job=LayoutReleases::default().into_job(1,1,t,r);
        job.begin_txn();
        let id=revalidate_grid(&mut job,root,320);
        println!("snapshot {:?}",layout_snapshot(&job,id));
        while job.rollback_txn(&mut Budget::new(16)).is_none() {}
    }
}
