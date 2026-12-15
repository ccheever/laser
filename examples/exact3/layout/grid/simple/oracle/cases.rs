// Force definite starts behind, at and ahead of the cursor. Include
// repeated hidden items and spans ending at and crossing the last line.
pub fn sparse_cases() {
    for n in 1..=8 {
        let mut t = SimpleTree::default();
        let root = t.insert(None, source(vec![length(24.); n], vec![]));
        for i in 0..32 {
            let mut s = BoxStyle {
                display: Display::Block,
                ..Default::default()
            };
            let start = (i * 5) % n;
            if i % 7 == 5 {
                s.display = Display::None;
            }
            s.grid_item.placement[0] = match i % 4 {
                0 => [GridLine::Line(1 + start as i32), GridLine::Auto],
                1 => [GridLine::Auto, GridLine::Span((1 + start) as u32)],
                2 => [GridLine::Line(1), GridLine::Span(n as u32)],
                _ => [GridLine::Auto; 2],
            };
            t.insert(Some(root), s);
        }
        let mut r = registry();
        exact_layout_block::register_block(&mut r);
        let mut job = LayoutReleases::default().into_job(1, 1, t, r);
        job.begin_txn();
        let id = revalidate_grid(&mut job, root, 320);
        println!("snapshot {:?}", layout_snapshot(&job, id));
        while job.rollback_txn(&mut Budget::new(16)).is_none() {}
    }
}

pub fn varying_tracks(){
    for seed in 0..18{
        let mut t=SimpleTree::default();
        let mut style=source(match seed%3 {
            0=>vec![GridTrackSize::Auto,GridTrackSize::Fr(1.),length(30.)],
            1=>vec![GridTrackSize::Fr(2.),GridTrackSize::Fr(1.),length(18.)],
            _=>vec![GridTrackSize::Auto;3]
        },vec![]);
        style.gap=[LengthValue::Px(2.);2];
        let root=t.insert(None,style);
        for i in 0..6{
            let mut s=BoxStyle{display:Display::Block,..Default::default()};
            s.size[1]=LengthValue::Px((i+5) as f32);
            if i==1 && seed%2==0 {s.grid_item.placement[0]=[GridLine::Span(2),GridLine::Auto];}
            if i==2 {s.position=Position::Relative;s.inset[0]=LengthValue::Px(1.);}
            if i==0 || seed%5==1 {s.size[0]=LengthValue::Px(13.);}
            if seed%4==1{s.min_size[0]=LengthValue::Px(4.);s.margin[1]=LengthValue::Px(1.);}
            if seed%4==3 && i==0{s.margin[0]=LengthValue::Auto;}
            t.insert(Some(root),s);
        }
        let mut r=registry();
        exact_layout_block::register_block(&mut r);
        let mut job=LayoutReleases::default().into_job(1,1,t,r);
        job.begin_txn();
        let id=revalidate_grid(&mut job,root,320);
        println!("snapshot {:?}",layout_snapshot(&job,id));
        while job.rollback_txn(&mut Budget::new(16)).is_none(){}
    }
}
